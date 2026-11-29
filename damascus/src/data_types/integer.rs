// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use super::ExpressionData;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Integer {
    value: i32,
    expression: Option<String>,
}

impl Default for Integer {
    fn default() -> Self {
        Self::new(0)
    }
}

impl From<i32> for Integer {
    fn from(value: i32) -> Self {
        Self::new(value)
    }
}

impl Add for Integer {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self::new(self.deref() + other.deref())
    }
}

impl Add<i32> for Integer {
    type Output = i32;

    fn add(self, other: i32) -> Self::Output {
        self.deref() + other
    }
}

impl AddAssign<i32> for Integer {
    fn add_assign(&mut self, other: i32) {
        *self = Self::new(self.value() + other);
    }
}

impl AddAssign for Integer {
    fn add_assign(&mut self, other: Self) {
        *self = Self::new(self.value() + other.value());
    }
}

impl Div for Integer {
    type Output = Self;

    fn div(self, other: Self) -> Self::Output {
        Self::new(self.deref() / other.deref())
    }
}

impl Div<i32> for Integer {
    type Output = i32;

    fn div(self, other: i32) -> Self::Output {
        self.deref() / other
    }
}

impl DivAssign<i32> for Integer {
    fn div_assign(&mut self, other: i32) {
        *self = Self::new(self.value() / other);
    }
}

impl DivAssign for Integer {
    fn div_assign(&mut self, other: Self) {
        *self = Self::new(self.value() / other.value());
    }
}

impl Mul for Integer {
    type Output = Self;

    fn mul(self, other: Self) -> Self::Output {
        Self::new(self.deref() * other.deref())
    }
}

impl Mul<i32> for Integer {
    type Output = i32;

    fn mul(self, other: i32) -> Self::Output {
        self.deref() * other
    }
}

impl MulAssign<i32> for Integer {
    fn mul_assign(&mut self, other: i32) {
        *self = Self::new(self.value() * other);
    }
}

impl MulAssign for Integer {
    fn mul_assign(&mut self, other: Self) {
        *self = Self::new(self.value() * other.value());
    }
}

impl Sub for Integer {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self::new(self.deref() - other.deref())
    }
}

impl Sub<i32> for Integer {
    type Output = i32;

    fn sub(self, other: i32) -> Self::Output {
        self.deref() - other
    }
}

impl SubAssign<i32> for Integer {
    fn sub_assign(&mut self, other: i32) {
        *self = Self::new(self.value() - other);
    }
}

impl SubAssign for Integer {
    fn sub_assign(&mut self, other: Self) {
        *self = Self::new(self.value() - other.value());
    }
}

impl ExpressionData<i32> for Integer {
    fn new(value: i32) -> Self {
        Self {
            value,
            expression: None,
        }
    }

    fn value(&self) -> i32 {
        self.value
    }

    fn deref(self) -> i32 {
        self.value
    }

    fn set_value(&mut self, new_value: i32) {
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
