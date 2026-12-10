use crate::Number;
use crate::vec2::Vec2;

#[derive(Clone, Copy)]
pub struct Rect<T: Number> {
    pub x: T,
    pub y: T,
    pub w: T,
    pub h: T
}

#[derive(Clone, Copy)]
pub struct Circle<T: Number> {
    pub pos: Vec2<T>,
    pub r: T,
}
 
pub enum Shape<T: Number> {
    Circle(Circle<T>),
    Rect(Rect<T>)
}