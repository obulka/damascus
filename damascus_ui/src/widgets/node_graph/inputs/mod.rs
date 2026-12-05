// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use damascus::graph::node_graph::{NodeGraph, inputs::InputId};

pub trait InputContext {
    type Inputs;

    fn hidden(_node_graph: &NodeGraph, _input_id: InputId) -> bool {
        false
    }

    fn disabled(_node_graph: &NodeGraph, _input_id: InputId) -> bool {
        false
    }
}
