use macroquad::prelude::*;

use crate::TILE_SIZE;

#[derive(Clone, Copy)]
pub enum PowerupKind {
    Speed,
    BlastRadius,
    BombCount,
    BombKick,
}

pub struct PowerupSprites {
    pub bomb_count: Texture2D,
    pub blast_radius: Texture2D,
    pub speed: Texture2D,
    pub bomb_kick: Texture2D,
}

pub struct Powerup {
    pub kind: PowerupKind,
    pub tile_x: i32,
    pub tile_y: i32,
}

impl Powerup {
    pub fn new(kind: PowerupKind, tile_x: i32, tile_y: i32) -> Self {
        Self {
            kind,
            tile_x,
            tile_y,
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

    pub fn draw(&self, sprites: &PowerupSprites) {
        let texture = match &self.kind {
            PowerupKind::Speed => &sprites.speed,
            PowerupKind::BlastRadius => &sprites.blast_radius,
            PowerupKind::BombCount => &sprites.bomb_count,
            PowerupKind::BombKick => &sprites.bomb_kick,
        };

        let time = get_time() as f32;
        let period = 2.0;
        let phase = time * std::f32::consts::TAU / period;
        let alpha = 0.25 + 0.35 * (0.5 + 0.5 * phase.sin());

        let color = Color::new(0.2, 1.0, 0.2, alpha);

        draw_rectangle(
            self.tile_x as f32 * TILE_SIZE,
            self.tile_y as f32 * TILE_SIZE,
            TILE_SIZE,
            TILE_SIZE,
            color,
        );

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
