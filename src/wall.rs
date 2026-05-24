use macroquad::prelude::*;

use crate::TILE_SIZE;

pub struct Wall {
    pub position: Vec2,
}

impl Wall {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            position: vec2(x, y),
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.position.x, self.position.y, TILE_SIZE, TILE_SIZE)
    }

    pub fn draw(&self, texture: &Texture2D) {
        draw_texture_ex(
            texture,
            self.position.x,
            self.position.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(TILE_SIZE, TILE_SIZE)),
                ..Default::default()
            },
        );
    }
}
