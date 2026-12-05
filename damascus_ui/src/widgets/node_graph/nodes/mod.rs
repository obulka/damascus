// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use glam::Vec2;

use damascus::{
    geometry::{ray::Ray2d, rectangle::Rectangle},
    graph::node_graph::{
        NodeGraph,
        inputs::InputId,
        nodes::{NodeId, node_data::NodeData},
    },
};

use crate::{type_conversion::ToPath, widgets::pan_zoom::PanZoom};

use super::inputs::InputContext;

mod light;
mod ray_marcher;

pub use light::LightContext;
pub use ray_marcher::RayMarcherContext;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct NodeContext {
    pub node_data: Option<NodeData>,
    pub label: String,
    pub shape: Rectangle,
}

impl NodeContext {
    pub fn new(label: String) -> Self {
        Self {
            node_data: None,
            label: label,
            shape: Rectangle::default().size(Vec2::new(100.0, 33.0)),
        }
    }

    pub fn node_data(mut self, node_data: NodeData) -> Self {
        self.node_data = Some(node_data);
        self
    }

    pub fn position(mut self, position: Vec2) -> Self {
        self.shape.center = position;
        self
    }

    pub fn shape(mut self, shape: Rectangle) -> Self {
        self.shape = shape;
        self
    }

    pub fn top_left(&self) -> Vec2 {
        self.shape.top_left()
    }

    pub fn local_to_canvas_path(&self, pan_zoom: &PanZoom) -> iced::widget::canvas::Path {
        pan_zoom.local_to_canvas_rectangle(&self.shape).to_path()
    }

    pub fn local_path(&self) -> iced::widget::canvas::Path {
        self.shape.to_path()
    }

    pub fn input_position(&self, input_index: f32, input_count: f32) -> Vec2 {
        let node_top_left: Vec2 = self.shape.top_left();

        let step_size: f32 = self.shape.size.x / input_count;
        let half_step_size: f32 = 0.5 * step_size;

        Vec2::new(
            node_top_left.x + input_index * step_size + half_step_size,
            node_top_left.y,
        )
    }

    pub fn output_position(&self, output_index: f32, output_count: f32) -> Vec2 {
        let node_bottom_left: Vec2 = self.shape.bottom_left();

        let step_size: f32 = self.shape.size.x / output_count;
        let half_step_size: f32 = 0.5 * step_size;

        Vec2::new(
            node_bottom_left.x + output_index * step_size + half_step_size,
            node_bottom_left.y,
        )
    }

    pub fn orbit_path(&self, orbit_distance: f32) -> Rectangle {
        let mut orbit_path: Rectangle = self.shape;
        orbit_path.uniform_expansion(orbit_distance);
        orbit_path
    }

    pub fn orbiting_text_position(
        &self,
        origin: Vec2,
        direction: Vec2,
        orbit_distance: f32,
        offset: f32,
    ) -> Option<Vec2> {
        let mut ray = Ray2d::new(origin, direction);
        ray.advance_in_direction(offset, Vec2::NEG_X);

        let text_path: Rectangle = self.orbit_path(orbit_distance);

        if let Some(intersection_distances) = ray.intersect_rectangle(&text_path) {
            Some(ray.position_at_distance(intersection_distances.y))
        } else {
            None
        }
    }
}

impl InputContext for NodeContext {
    type Inputs = ();

    // fn disabled(&self, node_graph: &NodeGraph, input_id: InputId) -> bool {
    //     false
    // }

    fn hidden(node_graph: &NodeGraph, input_id: InputId) -> bool {
        let node_id: NodeId = node_graph[input_id].node_id;

        match node_graph[node_id].data {
            NodeData::Light => LightContext::hidden(node_graph, input_id),
            // Self::Primitive => {

            // }
            NodeData::RayMarcher => RayMarcherContext::hidden(node_graph, input_id),
            _ => false,
        }
    }
}
