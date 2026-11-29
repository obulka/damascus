// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::{
    collections::HashMap,
    fmt,
    sync::{Arc, Mutex},
};

use glam::{UVec2, Vec2};
use iced;
use slotmap::{SecondaryMap, SlotMap};
use wgpu;

use damascus::{
    Enumerator,
    data_types::{ExpressionData, Float},
    geometry::rectangle::Rectangle,
    gpu::resources::BufferData,
    graph::node_graph::{inputs::input_data::InputData, nodes::NodeErrors, outputs::OutputId},
    textures::evaluators::{GPUTextureEvaluator, TextureEvaluator, view::TextureViewer},
};

use crate::app::Context;

use super::{
    Style, Widget,
    node_graph::{NodeGraphContext as NodeGraph, node::NodeContext},
    pan_zoom::{PanZoom, PanZoomMessage},
    panel::tabs::Tabs,
};

slotmap::new_key_type! { pub struct ViewportId; }

impl fmt::Display for ViewportId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ViewportContext {
    pub active_view: Option<u32>,
    pub views: HashMap<u32, OutputId>,
    pub node_context: NodeContext,
}

impl ViewportContext {
    pub fn active_output_id(&self) -> Option<&OutputId> {
        if let Some(view) = self.active_view {
            self.views.get(&view)
        } else {
            None
        }
    }

    pub fn clear_active_view_if_invalid(&mut self) -> Option<u32> {
        if let Some(active_view) = self.active_view
            && !self.views.contains_key(&active_view)
        {
            self.active_view = None;

            Some(active_view)
        } else {
            None
        }
    }

    pub fn clear_output_id(&mut self, output_id: OutputId) -> Option<u32> {
        self.views.retain(|_key, value| output_id != *value);
        self.clear_active_view_if_invalid()
    }
}

pub type Viewports = SlotMap<ViewportId, ViewportContext>;
pub type TextureViewers = SecondaryMap<ViewportId, TextureViewer>;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum ViewportMessage {
    PanZoom(PanZoomMessage),
    Resize(Vec2),
    GainChanged(Float),
    GammaChanged(Float),
    #[serde(skip)]
    ProgramEvent(iced::Event),
    #[default]
    None,
}

impl From<PanZoomMessage> for ViewportMessage {
    fn from(pan_zoom_message: PanZoomMessage) -> Self {
        Self::PanZoom(pan_zoom_message)
    }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct ViewportPipeline {
    texture_viewers: TextureViewers,
}

impl Default for ViewportPipeline {
    fn default() -> Self {
        Self {
            texture_viewers: TextureViewers::default(),
        }
    }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct ViewportPrimitive {
    viewport_id: Option<ViewportId>,
    #[serde(skip)]
    node_graph_context: Arc<Mutex<NodeGraph>>,
    active_output_id: Option<OutputId>,
    zoom: f32,
    pan: Vec2,
    gain: Float,
    gamma: Float,
}

impl Default for ViewportPrimitive {
    fn default() -> Self {
        Self {
            viewport_id: None,
            node_graph_context: Arc::default(),
            active_output_id: None,
            zoom: 1.0,
            pan: Vec2::ZERO,
            gain: Float::new(1.0),
            gamma: Float::new(1.0),
        }
    }
}

impl iced::widget::shader::Pipeline for ViewportPipeline {
    fn new(_device: &wgpu::Device, _queue: &wgpu::Queue, _format: wgpu::TextureFormat) -> Self {
        Self::default()
    }
}

impl iced::widget::shader::Primitive for ViewportPrimitive {
    type Pipeline = ViewportPipeline;

    fn prepare(
        &self,
        pipeline: &mut Self::Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &iced::Rectangle,
        _viewport: &iced::widget::shader::Viewport,
    ) {
        let Some(active_output_id) = self.active_output_id else {
            return;
        };
        let Some(viewport_id) = self.viewport_id else {
            return;
        };

        if !pipeline.texture_viewers.contains_key(viewport_id) {
            pipeline
                .texture_viewers
                .insert(viewport_id, TextureViewer::default().output_srgb());
        }

        let Some(texture_viewer) = pipeline.texture_viewers.get_mut(viewport_id) else {
            return;
        };

        texture_viewer.set_output_resolution(UVec2::new(bounds.width as u32, bounds.height as u32));

        texture_viewer.zoom = self.zoom;
        texture_viewer.pan = self.pan;
        texture_viewer.grade.gain = self.gain.value();
        texture_viewer.grade.gamma = self.gamma.value();

        let mut encoder: wgpu::CommandEncoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        if let Ok(mut node_graph) = self.node_graph_context.lock()
            && node_graph.graph.output_id_is_valid(active_output_id)
            && let Ok(input_data) =
                node_graph
                    .graph
                    .evaluate_output(&device, &queue, &mut encoder, &active_output_id)
        {
            queue.submit(Some(encoder.finish()));

            match input_data.try_to_texture_evaluator_id() {
                Ok(texture_evaluator_id) => {
                    if let Some(input_texture) =
                        node_graph.graph.scene_graph()[texture_evaluator_id].output_texture_view()
                    {
                        texture_viewer.set_input_texture_view(input_texture.clone());
                    }
                }
                Err(NodeErrors::InputDowncastError { data, .. }) => match data {
                    InputData::Mat4(_matrix) => {
                        // TODO could draw an axis overlay if viewing a matrix
                    }
                    _ => {}
                },
                _ => {}
            }
        }

        if texture_viewer.reconstruct_if_hash_changed(device) {
            texture_viewer.update_recompilation_hash();
            texture_viewer.update_reset_hash();
        } else if texture_viewer.recompile_if_hash_changed(device) {
            texture_viewer.update_reset_hash();
        } else if texture_viewer.reset_if_hash_changed() {
            texture_viewer.update_for_reevaluation(device);
        }

        let buffer_data: BufferData = texture_viewer.buffer_data();
        if let Some(render_resource) = texture_viewer.render_resource() {
            render_resource.write_bind_groups(queue, &buffer_data);
        }
    }

    fn draw(&self, pipeline: &Self::Pipeline, render_pass: &mut wgpu::RenderPass<'_>) -> bool {
        if self.active_output_id.is_none() {
            return true;
        }
        let Some(viewport_id) = self.viewport_id else {
            return true;
        };
        let Some(texture_viewer) = pipeline.texture_viewers.get(viewport_id) else {
            return true;
        };

        if let Some(render_resource) = texture_viewer.render_resource() {
            render_resource.paint(render_pass);
            true
        } else {
            false
        }
    }

    fn render(
        &self,
        pipeline: &Self::Pipeline,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        clip_bounds: &iced::Rectangle<u32>,
    ) {
        let Some(viewport_id) = self.viewport_id else {
            return;
        };
        let Some(texture_viewer) = pipeline.texture_viewers.get(viewport_id) else {
            return;
        };

        let render_pass_desc = wgpu::RenderPassDescriptor {
            label: Some("Render Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        };

        if let Some(render_resource) = texture_viewer.render_resource() {
            let mut render_pass: wgpu::RenderPass<'_> =
                encoder.begin_render_pass(&render_pass_desc);
            render_pass.set_viewport(
                clip_bounds.x as f32,
                clip_bounds.y as f32,
                clip_bounds.width as f32,
                clip_bounds.height as f32,
                0.0,
                1.0,
            );
            render_resource.paint(&mut render_pass);
        }
    }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct Viewport {
    #[serde(skip)]
    context: Arc<Mutex<Viewports>>,
    viewport_primitive: ViewportPrimitive,
    pan_zoom: PanZoom,
    #[serde(skip)]
    requesting_redraw: bool,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            context: Arc::default(),
            viewport_primitive: ViewportPrimitive::default(),
            pan_zoom: PanZoom::default(),
            requesting_redraw: false,
        }
    }
}

impl Viewport {
    pub fn id(&self) -> &Option<ViewportId> {
        &self.viewport_primitive.viewport_id
    }

    pub fn set_id(&mut self, id: ViewportId) {
        self.viewport_primitive.viewport_id = Some(id);
    }

    pub fn with_id(mut self, id: ViewportId) -> Self {
        self.set_id(id);
        self
    }

    pub fn default_label() -> String {
        Tabs::Viewport.variant_pascal_label()
    }

    pub fn label(&self) -> String {
        if let Some(viewport_id) = self.viewport_primitive.viewport_id
            && let Ok(viewports) = self.context.lock()
            && let Some(viewport) = viewports.get(viewport_id)
        {
            viewport.node_context.label.clone()
        } else {
            Self::default_label()
        }
    }

    pub fn active_output_id(&self) -> Option<OutputId> {
        if let Some(viewport_id) = self.viewport_primitive.viewport_id
            && let Ok(viewports) = self.context.lock()
            && let Some(viewport) = viewports.get(viewport_id)
            && let Some(ref active_view) = viewport.active_view
        {
            viewport.views.get(active_view).copied()
        } else {
            None
        }
    }

    pub fn closed(&mut self, _context: &mut Context) -> iced::Task<ViewportMessage> {
        if let Some(viewport_id) = self.viewport_primitive.viewport_id
            && let Ok(mut viewports) = self.context.lock()
            && let Ok(mut node_graph) = self.viewport_primitive.node_graph_context.lock()
        {
            node_graph.viewport_removed(&viewport_id);
            viewports.remove(viewport_id);
            self.viewport_primitive.viewport_id = None;
        }
        iced::Task::none()
    }

    pub fn create_viewport(&mut self, context: &mut Context) {
        if self.viewport_primitive.viewport_id.is_none()
            && let Ok(mut viewports) = context.viewports.lock()
            && let Ok(mut node_graph) = context.node_graph.lock()
        {
            self.viewport_primitive.viewport_id = Some(viewports.insert_with_key(|id| {
                let mut viewport_context = ViewportContext::default();
                viewport_context.node_context =
                    NodeContext::new(format!("{}{}", Self::default_label(), id));
                viewport_context
            }));

            node_graph.active_viewport = self.viewport_primitive.viewport_id;
        }
    }

    pub fn handle_mouse_event(
        &self,
        mouse_event: &iced::mouse::Event,
    ) -> iced::Task<ViewportMessage> {
        match mouse_event {
            iced::mouse::Event::CursorEntered => iced::Task::none(),
            iced::mouse::Event::CursorLeft => iced::Task::none(),
            iced::mouse::Event::CursorMoved { position } => iced::Task::done(
                PanZoomMessage::MoveCursor(Vec2::new(position.x, position.y)).into(),
            ),
            iced::mouse::Event::ButtonPressed(button) => match button {
                iced::mouse::Button::Left => iced::Task::none(),
                iced::mouse::Button::Right => iced::Task::none(),
                iced::mouse::Button::Middle => iced::Task::done(PanZoomMessage::BeginPan.into()),
                iced::mouse::Button::Back => iced::Task::none(),
                iced::mouse::Button::Forward => iced::Task::none(),
                _ => iced::Task::none(),
            },
            iced::mouse::Event::ButtonReleased(button) => match button {
                iced::mouse::Button::Left => iced::Task::none(),
                iced::mouse::Button::Right => iced::Task::none(),
                iced::mouse::Button::Middle => iced::Task::done(PanZoomMessage::EndPan.into()),
                iced::mouse::Button::Back => iced::Task::none(),
                iced::mouse::Button::Forward => iced::Task::none(),
                _ => iced::Task::none(),
            },
            iced::mouse::Event::WheelScrolled { delta: _ } => iced::Task::none(),
        }
    }

    pub fn handle_keyboard_event(
        &self,
        _keyboard_event: &iced::keyboard::Event,
    ) -> iced::Task<ViewportMessage> {
        // println!("{:?}", keyboard_event);
        // match keyboard_event {
        //     iced::keyboard::Event::KeyPressed { .. } => None,
        //     iced::keyboard::Event::KeyReleased {
        //         key,
        //         modified_key: _,
        //         physical_key: _,
        //         location: _,
        //         modifiers: _,
        //     } => match key {
        //         iced::keyboard::Key::Character(character) => {
        //         }
        //         _ => None,
        //     },
        //     iced::keyboard::Event::ModifiersChanged(_modifiers) => None,
        // }
        iced::Task::none()
    }
}

impl iced::widget::shader::Program<ViewportMessage> for Viewport {
    type State = iced::Rectangle;
    type Primitive = ViewportPrimitive;

    fn update(
        &self,
        state: &mut Self::State,
        event: &iced::Event,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Option<iced::widget::Action<ViewportMessage>> {
        if self.requesting_redraw || *state != bounds {
            *state = bounds;
            Some(iced::widget::Action::publish(
                PanZoomMessage::Resize(Rectangle {
                    center: Vec2::new(bounds.center_x(), bounds.center_y()),
                    size: Vec2::new(bounds.width, bounds.height),
                })
                .into(),
            ))
        } else {
            match event {
                iced::Event::Mouse(_) | iced::Event::Keyboard(_) => Some(
                    iced::widget::Action::publish(ViewportMessage::ProgramEvent(event.clone())),
                ),
                _ => None,
            }
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        _cursor: iced::mouse::Cursor,
        _bounds: iced::Rectangle,
    ) -> Self::Primitive {
        let mut viewport_primitive: ViewportPrimitive = self.viewport_primitive.clone();
        viewport_primitive.active_output_id = self.active_output_id();
        viewport_primitive.pan = self.pan_zoom.pan;
        viewport_primitive.zoom = self.pan_zoom.zoom();
        viewport_primitive
    }
}

impl Widget<ViewportMessage> for Viewport {
    fn on_create(&mut self, context: &mut Context) {
        // Initialize our pointers to the shared app data
        if !Arc::ptr_eq(&self.context, &context.viewports) {
            self.context = Arc::clone(&context.viewports);
        }
        if !Arc::ptr_eq(
            &self.viewport_primitive.node_graph_context,
            &context.node_graph,
        ) {
            self.viewport_primitive.node_graph_context = Arc::clone(&context.node_graph);
            self.create_viewport(context);
        }

        self.requesting_redraw = true;

        self.pan_zoom.on_create(context);
    }

    fn update(
        &mut self,
        context: &mut Context,
        message: ViewportMessage,
    ) -> iced::Task<ViewportMessage> {
        match message {
            ViewportMessage::ProgramEvent(event) => match event {
                iced::Event::Mouse(mouse_event) => self.handle_mouse_event(&mouse_event),
                iced::Event::Keyboard(keyboard_event) => {
                    if self.pan_zoom.cursor_in_bounds() {
                        self.handle_keyboard_event(&keyboard_event)
                    } else {
                        iced::Task::none()
                    }
                }
                _ => iced::Task::none(),
            },
            ViewportMessage::PanZoom(pan_zoom_message) => {
                match pan_zoom_message {
                    PanZoomMessage::Resize(_) => {
                        self.requesting_redraw = false;
                    }
                    _ => {}
                }

                self.pan_zoom
                    .update(context, pan_zoom_message)
                    .map(|pan_zoom_message| pan_zoom_message.into())
            }
            ViewportMessage::GainChanged(gain) => {
                self.viewport_primitive.gain = gain;
                iced::Task::none()
            }
            ViewportMessage::GammaChanged(gamma) => {
                self.viewport_primitive.gamma = gamma;
                iced::Task::none()
            }
            _ => iced::Task::none(),
        }
    }

    fn view<'a>(
        &'a self,
        _window_id: iced::window::Id,
        style: &'a Style,
    ) -> iced::Element<'a, ViewportMessage> {
        let current_gain: f32 = self.viewport_primitive.gain.value();
        let gain = style.slider(
            "f/4",
            0.0..=64.0,
            ..,
            current_gain,
            self.viewport_primitive.gain.expression(),
            style.float_input_step(),
            move |expression| -> ViewportMessage {
                ViewportMessage::GainChanged(Float::new(current_gain).with_expression(expression))
            },
            |value| -> ViewportMessage { ViewportMessage::GainChanged(Float::new(value)) },
            "The gain to apply in the viewer.",
            3,
        );
        let current_gamma: f32 = self.viewport_primitive.gamma.value();
        let gamma = style.slider(
            "γ",
            0.01..=64.0,
            0.01..,
            current_gamma,
            self.viewport_primitive.gamma.expression(),
            style.float_input_step(),
            move |expression| -> ViewportMessage {
                ViewportMessage::GammaChanged(Float::new(current_gamma).with_expression(expression))
            },
            |value| -> ViewportMessage { ViewportMessage::GammaChanged(Float::new(value)) },
            "The gamma to apply in the viewer.",
            3,
        );

        let toolbar = iced::widget::row![gain, gamma];

        let shader = iced::widget::mouse_area(
            iced::widget::shader(self)
                .width(iced::Length::Fill)
                .height(iced::Length::Fill),
        )
        .on_scroll(|scroll_delta| {
            PanZoomMessage::Zoom(match scroll_delta {
                iced::mouse::ScrollDelta::Lines { y, .. } => y * style.viewer_zoom_sensitivity(),
                iced::mouse::ScrollDelta::Pixels { y, .. } => y * style.viewer_zoom_sensitivity(),
            })
            .into()
        });

        iced::widget::column![toolbar, shader]
            .spacing(style.spacing())
            .padding(style.padding())
            .into()
    }
}
