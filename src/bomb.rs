use crate::player::Direction;
use macroquad::prelude::*;

use crate::TILE_SIZE;

pub struct Bomb {
    pub tile_x: i32,
    pub tile_y: i32,
    pub fuse: f32,
    pub radius: i32,
    pub moving_direction: Option<Direction>,
    pub move_timer: f32,
}

impl Bomb {
    pub fn new(tile_x: i32, tile_y: i32, fuse: f32, radius: i32) -> Self {
        Self {
            tile_x: tile_x,
            tile_y: tile_y,
            fuse: fuse,
            radius: radius,
            moving_direction: None,
            move_timer: 0.0,
        }
    }

    pub fn update(&mut self) {
        let delta = get_frame_time();
        self.fuse = self.fuse - delta;
    }

    pub fn draw(&self, texture: &Texture2D, time: f64) {
        let blink_speed = if self.fuse > 1.0 {
            0.0 // no blinking yet, blinking incoming
        } else if self.fuse > 0.5 {
            6.0
        } else if self.fuse > 0.2 {
            12.0
        } else {
            20.0
        };

        let color = if blink_speed == 0.0 {
            WHITE
        } else {
            let phase = (time as f32 * blink_speed) % 1.0;

            if phase < 0.5 {
                WHITE
            } else {
                // flash color (slightly red/yellow)
                Color::new(1.0, 0.2, 0.2, 1.0)
            }
        };

        draw_texture_ex(
            texture,
            self.tile_x as f32 * TILE_SIZE,
            self.tile_y as f32 * TILE_SIZE,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(TILE_SIZE, TILE_SIZE)),
                ..Default::default()
            },
        );
    }

    pub fn is_moving(&self) -> bool {
        self.moving_direction.is_some()
    }

    pub fn kick(&mut self, direction: Direction) {
        if !self.is_moving() {
            self.moving_direction = Some(direction);
            self.move_timer = 0.0;
        }
    }
}
