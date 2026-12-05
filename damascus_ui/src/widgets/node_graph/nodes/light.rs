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
    type Inputs = <LightNode as EvaluableNode>::Inputs;

    fn hidden(node_graph: &NodeGraph, input_id: InputId) -> bool {
        let node_id: NodeId = node_graph[input_id].node_id;

        match Self::Inputs::from_str(&node_graph[input_id].name) {
            Ok(variant) => match variant {
                Self::Inputs::Direction | Self::Inputs::Position | Self::Inputs::Iterations => {
                    let Ok(input) = node_graph.node_input(&node_id, &Self::Inputs::LightType)
                    else {
                        return false;
                    };

                    let Ok(light_type) = input.data.as_enum::<LightType>() else {
                        return false;
                    };

                    match light_type {
                        LightType::Directional => match variant {
                            Self::Inputs::Direction => false,
                            Self::Inputs::Position | Self::Inputs::Iterations => true,
                            _ => false,
                        },
                        LightType::Point => match variant {
                            Self::Inputs::Position => false,
                            Self::Inputs::Direction | Self::Inputs::Iterations => true,
                            _ => false,
                        },
                        LightType::Ambient => true,
                        LightType::AmbientOcclusion => match variant {
                            Self::Inputs::Iterations => false,
                            Self::Inputs::Direction | Self::Inputs::Position => true,
                            _ => false,
                        },
                    }
                }
                Self::Inputs::ShadowHardness => {
                    let Ok(input) = node_graph.node_input(&node_id, &Self::Inputs::SoftenShadows)
                    else {
                        return false;
                    };

                    let Ok(soften_shadows) = input.data.as_bool() else {
                        return false;
                    };

                    !soften_shadows
                }
                _ => false,
            },
            Err(_parse_error) => false,
        }
    }
}
