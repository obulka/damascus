// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use super::ExpressionData;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UnsignedInteger {
    value: u32,
    expression: Option<String>,
}

impl Default for UnsignedInteger {
    fn default() -> Self {
        Self::new(0)
    }
}

impl From<u32> for UnsignedInteger {
    fn from(value: u32) -> Self {
        Self::new(value)
    }
}

impl Add for UnsignedInteger {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self::new(self.deref() + other.deref())
    }
}

impl Add<u32> for UnsignedInteger {
    type Output = u32;

    fn add(self, other: u32) -> Self::Output {
        self.deref() + other
    }
}

impl AddAssign<u32> for UnsignedInteger {
    fn add_assign(&mut self, other: u32) {
        *self = Self::new(self.value() + other);
    }
}

impl AddAssign for UnsignedInteger {
    fn add_assign(&mut self, other: Self) {
        *self = Self::new(self.value() + other.value());
    }
}

impl Div for UnsignedInteger {
    type Output = Self;

    fn div(self, other: Self) -> Self::Output {
        Self::new(self.deref() / other.deref())
    }
}

impl Div<u32> for UnsignedInteger {
    type Output = u32;

    fn div(self, other: u32) -> Self::Output {
        self.deref() / other
    }
}

impl DivAssign<u32> for UnsignedInteger {
    fn div_assign(&mut self, other: u32) {
        *self = Self::new(self.value() / other);
    }
}

impl DivAssign for UnsignedInteger {
    fn div_assign(&mut self, other: Self) {
        *self = Self::new(self.value() / other.value());
    }
}

impl Mul for UnsignedInteger {
    type Output = Self;

    fn mul(self, other: Self) -> Self::Output {
        Self::new(self.deref() * other.deref())
    }
}

impl Mul<u32> for UnsignedInteger {
    type Output = u32;

    fn mul(self, other: u32) -> Self::Output {
        self.deref() * other
    }
}

impl MulAssign<u32> for UnsignedInteger {
    fn mul_assign(&mut self, other: u32) {
        *self = Self::new(self.value() * other);
    }
}

impl MulAssign for UnsignedInteger {
    fn mul_assign(&mut self, other: Self) {
        *self = Self::new(self.value() * other.value());
    }
}

impl Sub for UnsignedInteger {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self::new(self.deref() - other.deref())
    }
}

impl Sub<u32> for UnsignedInteger {
    type Output = u32;

    fn sub(self, other: u32) -> Self::Output {
        self.deref() - other
    }
}

impl SubAssign<u32> for UnsignedInteger {
    fn sub_assign(&mut self, other: u32) {
        *self = Self::new(self.value() - other);
    }
}

impl SubAssign for UnsignedInteger {
    fn sub_assign(&mut self, other: Self) {
        *self = Self::new(self.value() - other.value());
    }
}

impl ExpressionData<u32> for UnsignedInteger {
    fn new(value: u32) -> Self {
        Self {
            value,
            expression: None,
        }
    }

    fn value(&self) -> u32 {
        self.value
    }

    fn deref(self) -> u32 {
        self.value
    }

    fn set_value(&mut self, new_value: u32) {
        self.value = new_value;
    }

    fn has_expression(&self) -> bool {
        self.expression.is_some()
    }

    fn expression(&self) -> &str {
        match self.expression {
            Some(ref expression) => expression,
            None => "",
        }
    }

    fn set_expression(&mut self, new_expression: String) {
        self.expression = Some(new_expression);
        self.reevaluate();
    }
}
