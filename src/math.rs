use std::f32::consts::PI;
use std::ops::{Add, Mul, Neg, Sub};
use crate::vec2::{Vec2, UP, DOWN, LEFT, RIGHT};
use ordered_float::NotNan;

pub trait Number: 
    Copy + 
    Add<Output = Self> + 
    Sub<Output = Self> + 
    Mul<Output = Self> + 
    Neg 
{

}

impl_number!(i8, i16, i32, i64, i128, isize, f32, f64, NotNan<f32>);

#[derive(Clone, Copy)]
pub enum Angle {
    Deg(f32),
    Rad(f32),
}

impl Angle {

    
    /// Returns angle converted from degrees to radians.
    ///
    /// If angle already in radians, returns a copy of the angle.
    pub fn deg_to_rad(&self) -> Self {
        match self {
            Angle::Deg(a) => Angle::Rad(a / 180f32 * PI),
            Angle::Rad(_) => self.clone(),
        }
    }

    /// Returns angle converted from radians to degrees.
    ///
    /// If angle already in degrees, returns a copy of the angle.
    pub fn rad_to_deg(&self) -> Self {
        match self {
            Angle::Deg(_) => self.clone(),
            Angle::Rad(a) => Angle::Deg(a * 180f32 / PI),
        }
    }

    
}

pub enum Direction {
    Up, Down, Left, Right
}

impl Direction {
    pub fn as_vec2(self) -> Vec2<f32> {
        match self {
            Direction::Up => UP.clone(),
            Direction::Down => DOWN.clone(),
            Direction::Left => LEFT.clone(),
            Direction::Right => RIGHT.clone(),
        }
    }
}

impl From<Direction> for Vec2<f32> {
    fn from(value: Direction) -> Self {
        value.as_vec2()
    }
}