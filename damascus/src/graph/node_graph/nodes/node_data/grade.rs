// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::{collections::HashMap, ops::RangeInclusive};

use indoc::indoc;
use macro_rules_attribute::derive;

use crate::{
    EnumHashTraits,
    gpu::resources::TextureView,
    graph::{
        node_graph::{
            inputs::input_data::{InputData, NodeInputData},
            nodes::{NodeErrors, NodeResult, node_data::EvaluableNode},
            outputs::output_data::{NodeOutputData, OutputData},
        },
        scene_graph::{SceneGraph, SceneGraphId, SceneGraphIdType},
    },
    textures::evaluators::{TextureEvaluator, TextureEvaluatorId, TextureEvaluators, grade::Grade},
};

#[derive(Copy, Default, EnumHashTraits!)]
pub enum GradeInputData {
    #[default]
    Texture,
    BlackPoint,
    WhitePoint,
    Lift,
    Gain,
    Gamma,
    Invert,
    Transform,
}

impl NodeInputData for GradeInputData {
    fn default_data(&self) -> InputData {
        let default_grade = Grade::default();
        match self {
            Self::Texture => InputData::SceneGraphId(SceneGraphId::None),
            Self::BlackPoint => InputData::float(default_grade.black_point),
            Self::WhitePoint => InputData::float(default_grade.white_point),
            Self::Lift => InputData::float(default_grade.lift),
            Self::Gain => InputData::float(default_grade.gain),
            Self::Gamma => InputData::float(default_grade.gamma),
            Self::Invert => InputData::Bool(default_grade.invert),
            Self::Transform => InputData::mat4(default_grade.transform),
        }
    }

    fn help(&self) -> &str {
        match self {
            Self::Texture => indoc! {
                "A render pass which results in the production of the texture
                    to grade."
            },
            Self::BlackPoint => "The black point of the texture.",
            Self::WhitePoint => "The white point of the texture.",
            Self::Lift => "The lift to apply to the texture.",
            Self::Gain => "The gain to apply to the texture colour.",
            Self::Gamma => indoc! {
                "The gamma to apply to the texture. This is computed
                    by raising the colour to the power of 1/gamma."
            },
            Self::Invert => "Invert the colour.",
            Self::Transform => "A transormation matrix to apply in colour space",
        }
    }

    fn suggested_range(&self) -> Option<RangeInclusive<f64>> {
        match self {
            Self::BlackPoint | Self::WhitePoint | Self::Lift => Some(0.0..=1.0),
            Self::Gain => Some(1e-4..=10.),
            Self::Gamma => Some(1e-2..=2.),
            _ => None,
        }
    }
}

#[derive(Copy, Default, EnumHashTraits!)]
pub enum GradeOutputData {
    #[default]
    Grade,
}

impl NodeOutputData for GradeOutputData {
    fn default_data(&self) -> OutputData {
        match self {
            Self::Grade => OutputData::SceneGraphId(SceneGraphIdType::TextureEvaluator),
        }
    }

    fn help(&self) -> &str {
        match self {
            Self::Grade => "A graded image.",
        }
    }
}

pub struct GradeNode;

impl EvaluableNode for GradeNode {
    type Inputs = GradeInputData;
    type Outputs = GradeOutputData;

    fn output_data_is_compatible_with_input(
        output_data: &OutputData,
        input: &Self::Inputs,
    ) -> bool {
        match input {
            Self::Inputs::Texture => {
                *output_data == OutputData::SceneGraphId(SceneGraphIdType::TextureEvaluator)
            }
            Self::Inputs::Transform => *output_data == OutputData::Mat4,
            _ => false,
        }
    }

    fn update_from_data_map(
        scene_graph: &mut SceneGraph,
        data_map: &mut HashMap<String, InputData>,
        input_data: &InputData,
    ) -> NodeResult<()> {
        let texture_evaluator_id: &TextureEvaluatorId = input_data.as_texture_evaluator_id()?;

        let mut input_texture_views = Vec::<TextureView>::new();
        if let Ok(input_texture_evaluator_id) = Self::Inputs::Texture
            .from_data_map(data_map)?
            .try_to_texture_evaluator_id()
        {
            input_texture_views = scene_graph[input_texture_evaluator_id]
                .output_texture_view()
                .into_iter()
                .cloned()
                .collect();
        }

        match &mut scene_graph[*texture_evaluator_id] {
            TextureEvaluators::Grade(grade) => {
                grade.black_point = Self::Inputs::BlackPoint
                    .from_data_map(data_map)?
                    .try_to_float()?;
                grade.white_point = Self::Inputs::WhitePoint
                    .from_data_map(data_map)?
                    .try_to_float()?;
                grade.lift = Self::Inputs::Lift.from_data_map(data_map)?.try_to_float()?;
                grade.gain = Self::Inputs::Gain.from_data_map(data_map)?.try_to_float()?;
                grade.gamma = Self::Inputs::Gamma
                    .from_data_map(data_map)?
                    .try_to_float()?;
                grade.invert = Self::Inputs::Invert
                    .from_data_map(data_map)?
                    .try_to_bool()?;
                grade.transform = Self::Inputs::Transform
                    .from_data_map(data_map)?
                    .try_to_mat4()?;
                grade.set_input_texture_views(input_texture_views);

                Ok(())
            }
            _ => Err(NodeErrors::InvalidCachedData),
        }
    }

    fn evaluate(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        scene_graph: &mut SceneGraph,
        data_map: &mut HashMap<String, InputData>,
        cached_input_data: Option<InputData>,
        output: Self::Outputs,
    ) -> NodeResult<InputData> {
        let texture_evaluator_id: TextureEvaluatorId = match cached_input_data {
            Some(input_data) => input_data.try_to_texture_evaluator_id()?,
            None => scene_graph.add_texture_evaluator(TextureEvaluators::Grade(Grade::default())),
        };

        let scene_graph_id = InputData::SceneGraphId(texture_evaluator_id.into());

        Self::update_from_data_map(scene_graph, data_map, &scene_graph_id)?;

        scene_graph[texture_evaluator_id].evaluate(device, queue, encoder);

        match output {
            Self::Outputs::Grade => Ok(scene_graph_id),
        }
    }
}
