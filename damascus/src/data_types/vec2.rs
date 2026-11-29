// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::fmt::Debug;

use glam;
use num_traits::{AsPrimitive, FromPrimitive};

use super::{ExpressionData, Float, UnsignedInteger};

pub trait Vec2<T>: Default
where
    T: FromPrimitive + Copy + Debug + 'static,
    f64: AsPrimitive<T> + From<T>,
{
    fn new(x: T, y: T) -> Self;

    fn x(&self) -> &impl ExpressionData<T>;
    fn y(&self) -> &impl ExpressionData<T>;

    fn x_mut(&mut self) -> &mut impl ExpressionData<T>;
    fn y_mut(&mut self) -> &mut impl ExpressionData<T>;

    fn value(&self, index: usize) -> T {
        match index {
            0 => self.x().value(),
            1 => self.y().value(),
            _ => panic!("index out of bounds"),
        }
    }

    fn set_expression(&mut self, index: usize, expression: String) {
        match index {
            0 => self.x_mut().set_expression(expression),
            1 => self.y_mut().set_expression(expression),
            _ => {}
        }
    }

    fn with_expression(mut self, index: usize, expression: String) -> Self {
        self.set_expression(index, expression);
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Vec2f {
    pub x: Float,
    pub y: Float,
}

impl From<glam::Vec2> for Vec2f {
    fn from(value: glam::Vec2) -> Self {
        Self::new(value.x, value.y)
    }
}

impl From<Vec2f> for glam::Vec2 {
    fn from(value: Vec2f) -> Self {
        glam::Vec2::new(value.x.value(), value.y.value())
    }
}

impl Vec2<f32> for Vec2f {
    fn new(x: f32, y: f32) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
        }
    }

    fn x(&self) -> &impl ExpressionData<f32> {
        &self.x
    }

    fn y(&self) -> &impl ExpressionData<f32> {
        &self.y
    }

    fn x_mut(&mut self) -> &mut impl ExpressionData<f32> {
        &mut self.x
    }

    fn y_mut(&mut self) -> &mut impl ExpressionData<f32> {
        &mut self.y
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Vec2u {
    pub x: UnsignedInteger,
    pub y: UnsignedInteger,
}

impl From<glam::UVec2> for Vec2u {
    fn from(value: glam::UVec2) -> Self {
        Self::new(value.x, value.y)
    }
}

impl From<Vec2u> for glam::UVec2 {
    fn from(value: Vec2u) -> Self {
        glam::UVec2::new(value.x.value(), value.y.value())
    }
}

impl Vec2<u32> for Vec2u {
    fn new(x: u32, y: u32) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
        }
    }

    fn x(&self) -> &impl ExpressionData<u32> {
        &self.x
    }

    fn y(&self) -> &impl ExpressionData<u32> {
        &self.y
    }

    fn x_mut(&mut self) -> &mut impl ExpressionData<u32> {
        &mut self.x
    }

    fn y_mut(&mut self) -> &mut impl ExpressionData<u32> {
        &mut self.y
    }
}
