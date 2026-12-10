use std::collections::HashMap;

use macroquad::{prelude::*};
use ordered_float::NotNan;
use crate::vec2::Vec2;
use crate::shapes::{Rect};
use crate::cell::Cell;
use crate::math::{Number};
use crate::collide::CollisionBucket;

macro_rules! impl_number {
    ($($t:ty),*) => { $(impl Number for $t {})* };
}

pub mod vec2;
pub mod shapes;
pub mod cell;
pub mod collide;
pub mod math;

static W_WIDTH: i32 = 1000;
static W_HEIGHT: i32 = 800;

fn window_conf() -> Conf {
    Conf {
        window_title: "Cells".to_owned(),
        window_width: W_WIDTH,
        window_height: W_HEIGHT,
        ..Default::default()
    }
}

fn get_window_shape() -> Rect<f32> {
    Rect {
        x: 0 as f32, 
        y: 0 as f32, 
        w: W_WIDTH as f32, 
        h: W_HEIGHT as f32
    }
}

static DEFAULT_N_BUCKETS_X: f32 = 32f32;
static DEFAULT_N_BUCKETS_Y: f32 = 32f32;
static DEFAULT_N_CELLS: u32 = 1000;

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(miniquad::date::now() as u64);

    let mut main_cell = Cell::new(
        (W_WIDTH / 2) as f32, 
        (W_HEIGHT / 2) as f32, 
        10f32, 
        Color::from_rgba(255, 0, 0, 255)
    );

    main_cell.vel = Vec2::new(
        rand::gen_range(-1f32, 1f32),
        rand::gen_range(-1f32, 1f32)
    );

    let mut cells = Cell::random_batch(DEFAULT_N_CELLS, Some(false), None);
    
    cells.push(main_cell);

    let mut col_bucket_table: HashMap<Vec2<NotNan<f32>>, CollisionBucket> = HashMap::new();
    
    // TODO: Make this arguments
    let n_buckets_x: f32 = DEFAULT_N_BUCKETS_X;
    let n_buckets_y: f32 = DEFAULT_N_BUCKETS_Y;
    
    let bucket_width = (W_WIDTH as f32) / n_buckets_x;
    let bucket_height = (W_HEIGHT as f32) / n_buckets_y;
    
    for i in 0..(n_buckets_x as i32) {
        for j in 0..(n_buckets_y as i32) {
            let start = Vec2::new(i as f32 * bucket_width, j as f32 * bucket_height);
            col_bucket_table.insert(
                start.to_notnan(),
                CollisionBucket::new(
                    start,
                    Vec2::new(bucket_width, bucket_height)
                )
            );
        }
    }

    let mut pause = false;

    loop {
        if is_key_pressed(KeyCode::Space) {
            pause = !pause;
        }



        clear_background(BLACK);

        for c in &mut cells {
            c.draw();
            if !pause {
                c.r#move();
            }
        }

        for bucket in col_bucket_table.values_mut() {
            bucket.clear();
        }
        
        for (cell_idx, cell) in cells.iter().enumerate() {
            let x = ((cell.shape.pos.x / bucket_width) as i32) as f32 * bucket_width;
            let y = ((cell.shape.pos.y / bucket_height) as i32) as f32 * bucket_height;

            let cb_slot = col_bucket_table.get_mut(
                &Vec2::new(x, y).to_notnan()
            );
            if let Some(col_bucket) = cb_slot {
                col_bucket.add_member(cell_idx);
            }
        }

        #[allow(non_snake_case)]
        for bucket in col_bucket_table.values() {
            bucket.draw();
            let cols = bucket.scan_collission(&cells);
            for (memA_idx, memB_idx) in cols {
                if let Some((va, vb)) = Cell::bounce_velocities(&cells[memA_idx], &cells[memB_idx]) {
                    cells[memA_idx].vel = va;
                    cells[memB_idx].vel = vb;
                }
            }
        }

        next_frame().await;
    }
}
