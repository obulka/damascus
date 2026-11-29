// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::{
    fmt::Debug,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign},
};

use meval;
use num_traits::{AsPrimitive, FromPrimitive};

mod float;
mod integer;
mod mat3;
mod mat4;
mod unsigned_integer;
mod vec2;
mod vec3;
mod vec4;

pub use float::Float;
pub use integer::Integer;
pub use mat3::{Mat3, Mat3f};
pub use mat4::{Mat4, Mat4f};
pub use unsigned_integer::UnsignedInteger;
pub use vec2::{Vec2, Vec2f, Vec2u};
pub use vec3::{Vec3, Vec3f, Vec3u};
pub use vec4::{Vec4, Vec4f, Vec4u};

pub trait ExpressionData<T>:
    Add
    + Add<T>
    + AddAssign
    + AddAssign<T>
    + Default
    + Div
    + Div<T>
    + DivAssign
    + DivAssign<T>
    + From<T>
    + Mul
    + Mul<T>
    + MulAssign
    + MulAssign<T>
    + Sub
    + Sub<T>
    + SubAssign
    + SubAssign<T>
where
    T: FromPrimitive + Copy + Debug + 'static,
    f64: AsPrimitive<T> + From<T>,
{
    fn new(value: T) -> Self;

    fn evaluate(expression: &str) -> Option<T> {
        if let Ok(equation) = expression.parse::<meval::Expr>()
            // TODO && let Ok(function) = equation.bind("frame")
            && let Ok(evaluation) = equation.eval()
        {
            Some(evaluation.as_())
        } else {
            None
        }
    }

    fn reevaluate(&mut self) {
        if self.has_expression()
            && let Some(new_value) = Self::evaluate(self.expression())
        {
            self.set_value(new_value);
        }
    }

    fn deref(self) -> T;

    fn value(&self) -> T;
    fn set_value(&mut self, new_value: T);

    fn has_expression(&self) -> bool {
        !self.expression().is_empty()
    }

    fn expression(&self) -> &str {
        ""
    }

    fn set_expression(&mut self, expression: String) {
        if let Some(value) = Self::evaluate(&expression) {
            self.set_value(value);
        }
    }

    fn with_expression(mut self, expression: String) -> Self
    where
        Self: Sized,
    {
        self.set_expression(expression);
        self
    }
}
