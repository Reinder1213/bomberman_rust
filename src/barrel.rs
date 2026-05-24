use macroquad::prelude::*;

use crate::TILE_SIZE;

pub struct Barrel {
    pub tile_x: i32,
    pub tile_y: i32,
}

impl Barrel {
    pub fn new(tile_x: i32, tile_y: i32) -> Self {
        Self {
            tile_x: tile_x,
            tile_y: tile_y,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(
            self.tile_x as f32 * TILE_SIZE,
            self.tile_y as f32 * TILE_SIZE,
            TILE_SIZE,
            TILE_SIZE,
        )
    }

    pub fn draw(&self, texture: &Texture2D) {
        draw_texture_ex(
            texture,
            self.tile_x as f32 * TILE_SIZE,
            self.tile_y as f32 * TILE_SIZE,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(TILE_SIZE, TILE_SIZE)),
                ..Default::default()
            },
        );
    }
}
