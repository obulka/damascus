// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use glam::Vec2;
use slotmap::SparseSecondaryMap;

use damascus::{
    geometry::{ray::Ray2d, rectangle::Rectangle},
    graph::node_graph::{
        NodeGraph,
        inputs::InputId,
        nodes::node_data::{LightNode, NodeData},
    },
    lights::LightType,
};

use crate::{type_conversion::ToPath, widgets::pan_zoom::PanZoom};

// use super::inputs::InputContext;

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

    pub fn input_disabled(&self, node_graph: &NodeGraph, input_id: InputId) -> bool {}

    pub fn input_hidden(&self, node_graph: &NodeGraph, input_id: InputId) -> bool {
        let node_id: NodeId = node_graph[input_id].node_id;

        match node_graph[node_id].data {
            Self::Light => match LightNode::Inputs::from_str(node_graph[input_id].name) {
                Ok(variant) => match variant {
                    LightNode::Inputs::Direction
                    | LightNode::Inputs::Position
                    | LightNode::Inputs::Iterations => {
                        let Ok(input) = node_graph.node_input(LightNode::Inputs::LightType) else {
                            return false;
                        };

                        let Ok(light_type) = input.data.try_to_enum::<LightType>() else {
                            return false;
                        };

                        match light_type {
                            LightType::Directional => match variant {
                                LightNode::Inputs::Direction => false,
                                LightNode::Inputs::Position | LightNode::Inputs::Iterations => true,
                            },
                            LightType::Point => match variant {
                                LightNode::Inputs::Position => false,
                                LightNode::Inputs::Direction | LightNode::Inputs::Iterations => {
                                    true
                                }
                            },
                            LightType::Ambient => true,
                            LightType::AmbientOcclusion => match variant {
                                LightNode::Inputs::Iterations => false,
                                LightNode::Inputs::Direction | LightNode::Inputs::Position => true,
                            },
                        }
                    }
                    _ => false,
                },
                Err(_parse_error) => false,
            },
            // Self::Primitive => {

            // }
            // Self::RayMarcher => {

            // }
            _ => false,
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
