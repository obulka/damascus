// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::str::FromStr;

use damascus::{
    geometry::{Repetition, primitives::Shapes},
    graph::node_graph::{
        NodeGraph,
        inputs::InputId,
        nodes::{
            NodeId,
            node_data::{EvaluableNode, PrimitiveNode},
        },
    },
};

use super::super::inputs::InputContext;

pub struct PrimitiveContext;

impl InputContext for PrimitiveContext {
    type Inputs = <PrimitiveNode as EvaluableNode>::Inputs;

    fn hidden(node_graph: &NodeGraph, input_id: InputId) -> bool {
        let node_id: NodeId = node_graph[input_id].node_id;

        match Self::Inputs::from_str(&node_graph[input_id].name) {
            Ok(variant) => match variant {
                Self::Inputs::Radius
                | Self::Inputs::Radii
                | Self::Inputs::Height
                | Self::Inputs::HollowRadius
                | Self::Inputs::HollowHeight
                | Self::Inputs::SolidAngle
                | Self::Inputs::Width
                | Self::Inputs::Depth
                | Self::Inputs::Thickness
                | Self::Inputs::CornerRadius
                | Self::Inputs::Base
                | Self::Inputs::Normal
                | Self::Inputs::NegativeHeight
                | Self::Inputs::PositiveHeight
                | Self::Inputs::Angle
                | Self::Inputs::LowerRadius
                | Self::Inputs::UpperRadius
                | Self::Inputs::RingRadius
                | Self::Inputs::TubeRadius
                | Self::Inputs::CapAngle
                | Self::Inputs::RadialExtent
                | Self::Inputs::Power
                | Self::Inputs::Iterations
                | Self::Inputs::MaxSquareRadius
                | Self::Inputs::Scale
                | Self::Inputs::MinSquareRadius
                | Self::Inputs::FoldingLimit
                | Self::Inputs::EnableOrbitTrapColour => {
                    let Ok(input) = node_graph.node_input(&node_id, &Self::Inputs::Shape) else {
                        return false;
                    };

                    let Ok(shape) = input.data.as_enum::<Shapes>() else {
                        return false;
                    };

                    match shape {
                        Shapes::CappedCone | Shapes::RoundedCone => match variant {
                            Self::Inputs::Height
                            | Self::Inputs::LowerRadius
                            | Self::Inputs::UpperRadius => false,
                            _ => true,
                        },
                        Shapes::CappedTorus => match variant {
                            Self::Inputs::RingRadius
                            | Self::Inputs::TubeRadius
                            | Self::Inputs::CapAngle => false,
                            _ => true,
                        },
                        Shapes::Capsule => match variant {
                            Self::Inputs::Radius
                            | Self::Inputs::NegativeHeight
                            | Self::Inputs::PositiveHeight => false,
                            _ => true,
                        },
                        Shapes::Cone => match variant {
                            Self::Inputs::Angle | Self::Inputs::Height => false,
                            _ => true,
                        },
                        Shapes::CutSphere => match variant {
                            Self::Inputs::Radius | Self::Inputs::Height => false,
                            _ => true,
                        },
                        Shapes::Cylinder => match variant {
                            Self::Inputs::Radius | Self::Inputs::Height => false,
                            _ => true,
                        },
                        Shapes::DeathStar => match variant {
                            Self::Inputs::Radius
                            | Self::Inputs::HollowRadius
                            | Self::Inputs::HollowHeight => false,
                            _ => true,
                        },
                        Shapes::Ellipsoid => match variant {
                            Self::Inputs::Radii => false,
                            _ => true,
                        },
                        Shapes::HexagonalPrism => match variant {
                            Self::Inputs::Height | Self::Inputs::Depth => false,
                            _ => true,
                        },
                        Shapes::HollowSphere => match variant {
                            Self::Inputs::Radius
                            | Self::Inputs::Height
                            | Self::Inputs::Thickness => false,
                            _ => true,
                        },
                        Shapes::InfiniteCone => match variant {
                            Self::Inputs::Angle => false,
                            _ => true,
                        },
                        Shapes::InfiniteCylinder => match variant {
                            Self::Inputs::Radius => false,
                            _ => true,
                        },
                        Shapes::Link => match variant {
                            Self::Inputs::RingRadius
                            | Self::Inputs::TubeRadius
                            | Self::Inputs::Height => false,
                            _ => true,
                        },
                        Shapes::Mandelbox => match variant {
                            Self::Inputs::Scale
                            | Self::Inputs::Iterations
                            | Self::Inputs::MinSquareRadius
                            | Self::Inputs::FoldingLimit => false,
                            _ => true,
                        },
                        Shapes::Mandelbulb => match variant {
                            Self::Inputs::Power
                            | Self::Inputs::Iterations
                            | Self::Inputs::MaxSquareRadius => false,
                            _ => true,
                        },
                        Shapes::Octahedron => match variant {
                            Self::Inputs::RadialExtent => false,
                            _ => true,
                        },
                        Shapes::Plane => match variant {
                            Self::Inputs::Normal => false,
                            _ => true,
                        },
                        Shapes::RectangularPrism => match variant {
                            Self::Inputs::Width | Self::Inputs::Height | Self::Inputs::Depth => {
                                false
                            }
                            _ => true,
                        },
                        Shapes::RectangularPrismFrame => match variant {
                            Self::Inputs::Width
                            | Self::Inputs::Height
                            | Self::Inputs::Depth
                            | Self::Inputs::Thickness => false,
                            _ => true,
                        },
                        Shapes::Rhombus => match variant {
                            Self::Inputs::Width
                            | Self::Inputs::Height
                            | Self::Inputs::Depth
                            | Self::Inputs::CornerRadius => false,
                            _ => true,
                        },
                        Shapes::SolidAngle => match variant {
                            Self::Inputs::Radius | Self::Inputs::SolidAngle => false,
                            _ => true,
                        },
                        Shapes::Sphere => match variant {
                            Self::Inputs::Radius => false,
                            _ => true,
                        },
                        Shapes::Torus => match variant {
                            Self::Inputs::RingRadius | Self::Inputs::TubeRadius => false,
                            _ => true,
                        },
                        Shapes::TriangularPrism => match variant {
                            Self::Inputs::Base | Self::Inputs::Depth => false,
                            _ => true,
                        },
                    }
                }
                Self::Inputs::NegativeRepetitions
                | Self::Inputs::PositiveRepetitions
                | Self::Inputs::Spacing => {
                    let Ok(input) = node_graph.node_input(&node_id, &Self::Inputs::Repetition)
                    else {
                        return false;
                    };

                    let Ok(repetition) = input.data.as_enum::<Repetition>() else {
                        return false;
                    };

                    match repetition {
                        Repetition::Finite => false,
                        Repetition::Infinite => variant != Self::Inputs::Spacing,
                        Repetition::None => true,
                    }
                }
                Self::Inputs::WallThickness => {
                    let Ok(input) = node_graph.node_input(&node_id, &Self::Inputs::Hollow) else {
                        return false;
                    };

                    let Ok(hollow) = input.data.as_bool() else {
                        return false;
                    };

                    !hollow
                }
                Self::Inputs::Elongation => {
                    let Ok(input) = node_graph.node_input(&node_id, &Self::Inputs::Elongate) else {
                        return false;
                    };

                    let Ok(elongate) = input.data.as_bool() else {
                        return false;
                    };

                    !elongate
                }
                Self::Inputs::BlendType | Self::Inputs::BlendStrength => {
                    let Ok(input) = node_graph.node_input(&node_id, &Self::Inputs::BoundingVolume)
                    else {
                        return false;
                    };

                    let Ok(bounding_volume) = input.data.as_bool() else {
                        return false;
                    };

                    *bounding_volume
                }
                _ => false,
            },
            Err(_parse_error) => false,
        }
    }
}
