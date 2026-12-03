// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::str::FromStr;

use damascus::{
    graph::node_graph::{
        NodeGraph,
        inputs::InputId,
        nodes::{
            NodeId,
            node_data::{EvaluableNode, LightNode},
        },
    },
    lights::LightType,
};

use super::super::inputs::InputContext;

pub struct LightContext;

impl InputContext for LightContext {
    fn hidden(node_graph: &NodeGraph, input_id: InputId) -> bool {
        let node_id: NodeId = node_graph[input_id].node_id;

        match <LightNode as EvaluableNode>::Inputs::from_str(&node_graph[input_id].name) {
            Ok(variant) => match variant {
                <LightNode as EvaluableNode>::Inputs::Direction
                | <LightNode as EvaluableNode>::Inputs::Position
                | <LightNode as EvaluableNode>::Inputs::Iterations => {
                    let Ok(input) = node_graph
                        .node_input(&node_id, &<LightNode as EvaluableNode>::Inputs::LightType)
                    else {
                        return false;
                    };

                    let Ok(light_type) = input.data.clone().try_to_enum::<LightType>() else {
                        return false;
                    };

                    match light_type {
                        LightType::Directional => match variant {
                            <LightNode as EvaluableNode>::Inputs::Direction => false,
                            <LightNode as EvaluableNode>::Inputs::Position
                            | <LightNode as EvaluableNode>::Inputs::Iterations => true,
                            _ => false,
                        },
                        LightType::Point => match variant {
                            <LightNode as EvaluableNode>::Inputs::Position => false,
                            <LightNode as EvaluableNode>::Inputs::Direction
                            | <LightNode as EvaluableNode>::Inputs::Iterations => true,
                            _ => false,
                        },
                        LightType::Ambient => true,
                        LightType::AmbientOcclusion => match variant {
                            <LightNode as EvaluableNode>::Inputs::Iterations => false,
                            <LightNode as EvaluableNode>::Inputs::Direction
                            | <LightNode as EvaluableNode>::Inputs::Position => true,
                            _ => false,
                        },
                    }
                }
                _ => false,
            },
            Err(_parse_error) => false,
        }
    }
}
