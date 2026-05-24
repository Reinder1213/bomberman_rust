use macroquad::prelude::*;

use crate::{TILE_SIZE, barrel::Barrel, wall::Wall};

pub fn tile_to_world(tile_x: i32, tile_y: i32) -> Vec2 {
    vec2(tile_x as f32 * TILE_SIZE, tile_y as f32 * TILE_SIZE)
}

pub fn world_to_tile(position: Vec2) -> (i32, i32) {
    let tile_x = (position.x / TILE_SIZE) as i32;
    let tile_y = (position.y / TILE_SIZE) as i32;
    (tile_x, tile_y)
}

pub fn is_wall_at_tile(position: Vec2, walls: &[Wall]) -> bool {
    walls.iter().any(|wall| {
        position.x == wall.position.x / TILE_SIZE && position.y == wall.position.y / TILE_SIZE
    })
}

pub fn is_barrel_at_tile(position: Vec2, barrels: &[Barrel]) -> bool {
    barrels
        .iter()
        .any(|barrel| position.x == barrel.tile_x as f32 && position.y == barrel.tile_y as f32)
}
