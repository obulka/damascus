// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::fmt::Debug;

use glam;
use num_traits::{AsPrimitive, FromPrimitive};

use super::{Vec3, Vec3f};

pub trait Mat3<T>: Default
where
    T: FromPrimitive + Copy + Debug + 'static,
    f64: AsPrimitive<T> + From<T>,
{
    fn new(m00: T, m01: T, m02: T, m10: T, m11: T, m12: T, m20: T, m21: T, m22: T) -> Self;

    fn x_axis(&self) -> &impl Vec3<T>;
    fn y_axis(&self) -> &impl Vec3<T>;
    fn z_axis(&self) -> &impl Vec3<T>;

    fn x_axis_mut(&mut self) -> &mut impl Vec3<T>;
    fn y_axis_mut(&mut self) -> &mut impl Vec3<T>;
    fn z_axis_mut(&mut self) -> &mut impl Vec3<T>;

    fn value(&self, column: usize, row: usize) -> T {
        match column {
            0 => self.x_axis().value(row),
            1 => self.y_axis().value(row),
            2 => self.z_axis().value(row),
            _ => panic!("index out of bounds"),
        }
    }

    fn set_expression(&mut self, column: usize, row: usize, expression: String) {
        match column {
            0 => self.x_axis_mut().set_expression(row, expression),
            1 => self.y_axis_mut().set_expression(row, expression),
            2 => self.z_axis_mut().set_expression(row, expression),
            _ => {}
        }
    }

    fn with_expression(mut self, column: usize, row: usize, expression: String) -> Self {
        self.set_expression(column, row, expression);
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mat3f {
    pub x_axis: Vec3f,
    pub y_axis: Vec3f,
    pub z_axis: Vec3f,
}

impl From<glam::Mat3> for Mat3f {
    fn from(value: glam::Mat3) -> Self {
        Self::new(
            value.x_axis.x,
            value.x_axis.y,
            value.x_axis.z,
            value.y_axis.x,
            value.y_axis.y,
            value.y_axis.z,
            value.z_axis.x,
            value.z_axis.y,
            value.z_axis.z,
        )
    }
}

impl From<Mat3f> for glam::Mat3 {
    fn from(value: Mat3f) -> Self {
        glam::Mat3::from_cols(
            value.x_axis.into(),
            value.y_axis.into(),
            value.z_axis.into(),
        )
    }
}

impl Mat3<f32> for Mat3f {
    fn new(
        m00: f32,
        m01: f32,
        m02: f32,
        m10: f32,
        m11: f32,
        m12: f32,
        m20: f32,
        m21: f32,
        m22: f32,
    ) -> Self {
        Self {
            x_axis: Vec3f::new(m00, m01, m02),
            y_axis: Vec3f::new(m10, m11, m12),
            z_axis: Vec3f::new(m20, m21, m22),
        }
    }

    fn x_axis(&self) -> &impl Vec3<f32> {
        &self.x_axis
    }

    fn y_axis(&self) -> &impl Vec3<f32> {
        &self.y_axis
    }

    fn z_axis(&self) -> &impl Vec3<f32> {
        &self.z_axis
    }

    fn x_axis_mut(&mut self) -> &mut impl Vec3<f32> {
        &mut self.x_axis
    }

    fn y_axis_mut(&mut self) -> &mut impl Vec3<f32> {
        &mut self.y_axis
    }

    fn z_axis_mut(&mut self) -> &mut impl Vec3<f32> {
        &mut self.z_axis
    }
}
