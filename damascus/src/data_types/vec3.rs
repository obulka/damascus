// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::fmt::Debug;

use glam;
use num_traits::{AsPrimitive, FromPrimitive};

use super::{ExpressionData, Float, UnsignedInteger};

pub trait Vec3<T>: Default
where
    T: FromPrimitive + Copy + Debug + 'static,
    f64: AsPrimitive<T> + From<T>,
{
    fn new(x: T, y: T, z: T) -> Self;

    fn x(&self) -> &impl ExpressionData<T>;
    fn y(&self) -> &impl ExpressionData<T>;
    fn z(&self) -> &impl ExpressionData<T>;

    fn x_mut(&mut self) -> &mut impl ExpressionData<T>;
    fn y_mut(&mut self) -> &mut impl ExpressionData<T>;
    fn z_mut(&mut self) -> &mut impl ExpressionData<T>;

    fn value(&self, index: usize) -> T {
        match index {
            0 => self.x().value(),
            1 => self.y().value(),
            2 => self.z().value(),
            _ => panic!("index out of bounds"),
        }
    }

    fn set_expression(&mut self, index: usize, expression: String) {
        match index {
            0 => self.x_mut().set_expression(expression),
            1 => self.y_mut().set_expression(expression),
            2 => self.z_mut().set_expression(expression),
            _ => {}
        }
    }

    fn with_expression(mut self, index: usize, expression: String) -> Self {
        self.set_expression(index, expression);
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Vec3f {
    pub x: Float,
    pub y: Float,
    pub z: Float,
}

impl From<glam::Vec3> for Vec3f {
    fn from(value: glam::Vec3) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}

impl From<Vec3f> for glam::Vec3 {
    fn from(value: Vec3f) -> Self {
        glam::Vec3::new(value.x.value(), value.y.value(), value.z.value())
    }
}

impl Vec3<f32> for Vec3f {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
            z: z.into(),
        }
    }

    fn x(&self) -> &impl ExpressionData<f32> {
        &self.x
    }

    fn y(&self) -> &impl ExpressionData<f32> {
        &self.y
    }

    fn z(&self) -> &impl ExpressionData<f32> {
        &self.z
    }

    fn x_mut(&mut self) -> &mut impl ExpressionData<f32> {
        &mut self.x
    }

    fn y_mut(&mut self) -> &mut impl ExpressionData<f32> {
        &mut self.y
    }

    fn z_mut(&mut self) -> &mut impl ExpressionData<f32> {
        &mut self.z
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Vec3u {
    pub x: UnsignedInteger,
    pub y: UnsignedInteger,
    pub z: UnsignedInteger,
}

impl From<glam::UVec3> for Vec3u {
    fn from(value: glam::UVec3) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}

impl From<Vec3u> for glam::UVec3 {
    fn from(value: Vec3u) -> Self {
        glam::UVec3::new(value.x.value(), value.y.value(), value.z.value())
    }
}

impl Vec3<u32> for Vec3u {
    fn new(x: u32, y: u32, z: u32) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
            z: z.into(),
        }
    }

    fn x(&self) -> &impl ExpressionData<u32> {
        &self.x
    }

    fn y(&self) -> &impl ExpressionData<u32> {
        &self.y
    }

    fn z(&self) -> &impl ExpressionData<u32> {
        &self.z
    }

    fn x_mut(&mut self) -> &mut impl ExpressionData<u32> {
        &mut self.x
    }

    fn y_mut(&mut self) -> &mut impl ExpressionData<u32> {
        &mut self.y
    }

    fn z_mut(&mut self) -> &mut impl ExpressionData<u32> {
        &mut self.z
    }
}
