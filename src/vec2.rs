use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};
use ordered_float::NotNan;
use crate::math::Number;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vec2<T: Number> {
    pub x: T,
    pub y: T
}

pub static UP: Vec2::<f32> = Vec2::<f32>::new_const(0f32, -1f32);
pub static DOWN: Vec2::<f32> = Vec2::<f32>::new_const(0f32, 1f32);
pub static LEFT: Vec2::<f32> = Vec2::<f32>::new_const(-1f32, 0f32);
pub static RIGHT: Vec2::<f32> = Vec2::<f32>::new_const(1f32, 0f32);

impl Vec2<f32> {
    pub fn diff(&self, other: &Vec2<f32>) -> Vec2<f32> {
        *other - *self
    }

    pub fn magnitude(&self) -> f32 {
        self.x.hypot(self.y)
    }

    pub fn dist(&self, other: &Vec2<f32>) -> f32 {
        self.diff(other).magnitude()
    }

    pub fn to_notnan(&self) -> Vec2<NotNan<f32>> {
        let x = NotNan::new(self.x);
        let y = NotNan::new(self.y);
        if x.is_err() || y.is_err() {
            panic!("Attempt to convert NaN Vec2<f32> to NotNan")
        }

        let x = x.unwrap();
        let y = y.unwrap();

        Vec2::<NotNan<f32>> {
            x, y
        }
    }
}

impl<T: Number + Add> Vec2<T> {
    pub fn new(x: T, y: T) -> Self {
        Vec2 {x, y}
    }

    pub const fn new_const(x: T, y: T) -> Self {
        Vec2 {x, y}
    }
}

impl<T: Number + Add> Add for Vec2<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<T: Number + Mul> Mul<T> for Vec2<T> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl<T: Number + Add> AddAssign for Vec2<T> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl<T: Number + Neg<Output = T>> Neg for Vec2<T> {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y)
    }
}

impl<T: Number + Sub> Sub for Vec2<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<T: Number + Sub> SubAssign for Vec2<T> {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}