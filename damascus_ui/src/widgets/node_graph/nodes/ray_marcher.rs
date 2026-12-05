// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::str::FromStr;

use damascus::graph::node_graph::{
    NodeGraph,
    inputs::InputId,
    nodes::{
        NodeId,
        node_data::{EvaluableNode, RayMarcherNode},
    },
};

use super::super::inputs::InputContext;

pub struct RayMarcherContext;

impl InputContext for RayMarcherContext {
    type Inputs = <RayMarcherNode as EvaluableNode>::Inputs;

    fn hidden(node_graph: &NodeGraph, input_id: InputId) -> bool {
        let node_id: NodeId = node_graph[input_id].node_id;

        match Self::Inputs::from_str(&node_graph[input_id].name) {
            Ok(variant) => match variant {
                Self::Inputs::MaxLightSamplingBounces
                | Self::Inputs::SampleAtmosphere
                | Self::Inputs::LightSamplingBias
                | Self::Inputs::SecondarySampling => {
                    let Ok(input) = node_graph.node_input(&node_id, &Self::Inputs::LightSampling)
                    else {
                        return false;
                    };

                    let Ok(light_sampling) = input.data.as_bool() else {
                        return false;
                    };

                    !light_sampling
                }
                _ => false,
            },
            Err(_parse_error) => false,
        }
    }
}
