use macroquad::{rand, color::Color, shapes::draw_circle};
use crate::{W_HEIGHT, W_WIDTH, get_window_shape};
use crate::shapes::{Shape, Circle};
use crate::vec2::Vec2;
use crate::collide::{Collide, Collision, WindowCollision};

impl Collide<f32> for Cell {
    fn get_collider(&self) -> Shape<f32> {
        Shape::Circle(self.shape)
    }
    
    fn is_collision(&self, other: &impl Collide<f32>) -> Collision<f32> {
        let c1 = self.shape;

        match other.get_collider() {
            Shape::<f32>::Circle(c2) => {
                let d = c1.r + c2.r;

                let real_d = c1.pos.dist(&c2.pos);

                if real_d <= d { 
                    Collision::Hit(other.get_collider() )
                } else {
                    Collision::None
                }
            },
            Shape::<f32>::Rect(r) => {
                todo!();
            },
        }
    }
    
    fn fully_in_window(&self) -> WindowCollision {
        let c = self.shape;
        let w = get_window_shape();

        let outside = c.pos.x + c.r < w.x
        || c.pos.x - c.r > w.x + w.w
        || c.pos.y + c.r < w.y
        || c.pos.y - c.r > w.y + w.h;

        if outside {
            return WindowCollision::Outside;
        }

        // Sticking out on one side
        if c.pos.x - c.r < w.x {
            WindowCollision::Protruding(crate::math::Direction::Left)
        } else if c.pos.x + c.r > w.x + w.w {
            WindowCollision::Protruding(crate::math::Direction::Right)
        } else if c.pos.y - c.r < w.y {
            WindowCollision::Protruding(crate::math::Direction::Up)
        } else if c.pos.y + c.r > w.y + w.h {
            WindowCollision::Protruding(crate::math::Direction::Down)
        } else {
            WindowCollision::Inside
        }
    }
    
    fn partially_in_window(&self) -> bool {
        todo!();
    }
}

pub struct Cell {
    pub shape: Circle<f32>,
    pub vel: Vec2<f32>,
    pub color: Color,
}

impl Cell {
    pub fn new(x: f32, y: f32, r: f32, color: Color) -> Self {
        Cell {
            shape: Circle { pos: Vec2::<f32>::new(x, y), r: r}, 
            vel: Vec2::<f32>::new(0f32, 0f32),
            color: color
        }
    }

    pub fn draw(&self) {
        draw_circle(self.shape.pos.x, self.shape.pos.y, self.shape.r, self.color);
    }

    pub fn r#move(&mut self) {
        self.shape.pos += self.vel;
        match self.fully_in_window() {
            WindowCollision::Inside => {},
            WindowCollision::Protruding(direction) => {
                self.bounce_wall(direction.as_vec2());
            },
            WindowCollision::Outside => todo!(),
        };
    }

    pub fn bounce_wall(&mut self, wall_at: Vec2<f32>) {
        let w = get_window_shape();
        let r = self.shape.r;

        if wall_at.x != 0f32 {
            // Left/right wall: flip horizontal velocity, push back inside
            self.vel.x = -self.vel.x;
            self.shape.pos.x = if wall_at.x < 0f32 { w.x + r } else { w.x + w.w - r };
        } else {
            // Top/bottom wall: flip vertical velocity, push back inside
            self.vel.y = -self.vel.y;
            self.shape.pos.y = if wall_at.y < 0f32 { w.y + r } else { w.y + w.h - r };
        }
    }

    /// Returns the new (a_vel, b_vel) after an elastic bounce, or None if
    /// the cells are not approaching each other.
    pub fn bounce_velocities(a: &Cell, b: &Cell) -> Option<(Vec2<f32>, Vec2<f32>)> {
        let dx = b.shape.pos.x - a.shape.pos.x;
        let dy = b.shape.pos.y - a.shape.pos.y;
        let len = dx.hypot(dy);
        if len == 0f32 {
            return None;
        }
        let (nx, ny) = (dx / len, dy / len);

        // Speed along the normal: positive means the cells are approaching
        let along = (a.vel.x - b.vel.x) * nx + (a.vel.y - b.vel.y) * ny;
        if along <= 0f32 {
            return None;
        }

        // Equal masses, elastic: the normal components swap
        Some((
            Vec2::new(a.vel.x - along * nx, a.vel.y - along * ny),
            Vec2::new(b.vel.x + along * nx, b.vel.y + along * ny),
        ))
    }

    pub fn random_batch(n: u32, r#static: Option<bool>, r: Option<f32>) -> Vec<Cell> {
        let mut output: Vec<Cell> = vec![];

        let r = r.unwrap_or(5f32);
        let r#static = r#static.unwrap_or(true);

        for _ in 0..n {
            let color = Color::from_rgba(
                rand::gen_range(0, 255),
                rand::gen_range(0, 255),
                rand::gen_range(0, 255),
                255
            );

            output.push(
                Self::new(
                    rand::gen_range(0f32, W_WIDTH as f32 - r),
                    rand::gen_range(0f32, W_HEIGHT as f32 - r),
                    r,
                    color
                )
            );

            if !r#static {
                output.last_mut().unwrap().vel = Vec2::new(
                    rand::gen_range(-1f32, 1f32),
                    rand::gen_range(-1f32, 1f32)
                );
            }
        }

        output
    }
}