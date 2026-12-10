use crate::Number;
use crate::vec2::Vec2;
use crate::shapes::Shape;

pub trait Collide<T: Number> {
    fn get_collider(&self) -> Shape<T>;
    
    fn is_collision(&self, other: &impl Collide<T>) -> Collision<T>;

    fn fully_in_window(&self) -> WindowCollision;
    fn partially_in_window(&self) -> bool;
}

pub struct CollisionBucket {
    pub start: Vec2<f32>,
    pub dims: Vec2<f32>,
    members: Vec<usize>
}

impl CollisionBucket {
    pub fn new(start: Vec2<f32>, dims: Vec2<f32>) -> Self {
        Self {
            start,
            dims,
            members: vec![]
        }
    }

    pub fn batch_add_members(&mut self, members: &[usize]) {
        self.members.append(&mut members.to_vec());
    }

    pub fn add_member(&mut self, member: usize) {
        self.members.push(member);
    }

    #[allow(non_snake_case)]
    pub fn scan_collission<T: Collide<f32>>(&self, collidable_objects: &Vec<T>) -> Vec<(usize, usize)> {
        let mut collissions = vec![];
        for memA_idx in &self.members {
            let memA = &collidable_objects[*memA_idx];
            for memB_idx in &self.members {
                let memB = &collidable_objects[*memB_idx];
                if memA_idx == memB_idx {
                    continue;
                }
                if let Collision::Hit(_) = memA.is_collision(memB) { // reference to a reference :sob:
                    collissions.push(
                        (*memA_idx, *memB_idx)
                    )
                }
            }
        };
        collissions
    }

    pub fn has_members(&self) -> bool {
        !self.members.is_empty()
    }

    pub fn clear(&mut self) {
        self.members.clear();
    }

    pub fn draw(&self) {
        let color_w_mem = macroquad::color::Color::from_rgba(
            255, 0, 0, 80
        );
        let color_wo_mem = macroquad::color::Color::from_rgba(
            155, 0, 0, 80
        );

        macroquad::shapes::draw_rectangle(
            self.start.x,
            self.start.y,
            self.dims.x,
            self.dims.y,
            if self.has_members() {color_w_mem} else {color_wo_mem}
        );
        macroquad::shapes::draw_rectangle_lines(
            self.start.x,
            self.start.y,
            self.dims.x,
            self.dims.y,
            2.5,
            macroquad::color::Color::from_rgba(
                255, 100, 0, 80
            )
        );
    }
}



type Collider<T> = Shape<T>;

pub enum Collision<T: Number> {
    None,
    Hit(Collider<T>)
}

pub enum WindowCollision {
    Inside,
    Protruding(crate::math::Direction),
    Outside,
}
