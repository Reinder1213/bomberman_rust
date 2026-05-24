use macroquad::prelude::*;

use crate::TILE_SIZE;

pub struct Explosion {
    pub tiles: Vec<Vec2>,
    pub lifetime: f32,
}

impl Explosion {
    pub fn new(tiles: Vec<Vec2>, lifetime: f32) -> Self {
        Self {
            tiles: tiles,
            lifetime: lifetime,
        }
    }

    pub fn update(&mut self) {
        let delta = get_frame_time();
        self.lifetime = self.lifetime - delta;
    }

    pub fn draw(&self, time: f64) {
        let color;
        let phase = (time as f32 * 12.0) % 1.0;

        if phase < 0.5 {
            color = YELLOW;
        } else {
            color = RED;
        }

        for tile in &self.tiles {
            draw_rectangle(
                tile.x as f32 * TILE_SIZE,
                tile.y as f32 * TILE_SIZE,
                TILE_SIZE,
                TILE_SIZE,
                color,
            );
        }
    }
}
