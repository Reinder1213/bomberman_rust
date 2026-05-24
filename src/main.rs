use macroquad::audio::*;
use macroquad::prelude::*;

mod barrel;
mod bomb;
mod explosion;
mod game;
mod grid;
mod player;
mod powerup;
mod sounds;
mod wall;

use crate::{game::Game, player::PlayerSprites, powerup::PowerupSprites, sounds::GameSounds};

pub const TILE_SIZE: f32 = 48.0;
pub const GRID_WIDTH: i32 = 15;
pub const GRID_HEIGHT: i32 = 15;

#[macroquad::main(window_conf)]
async fn main() {
    let player_textures = PlayerSprites {
        idle_up: load_texture("assets/player/player_06.png").await.unwrap(),
        idle_down: load_texture("assets/player/player_03.png").await.unwrap(),
        idle_left: load_texture("assets/player/player_18.png").await.unwrap(),
        idle_right: load_texture("assets/player/player_15.png").await.unwrap(),

        walk_up_1: load_texture("assets/player/player_07.png").await.unwrap(),
        walk_up_2: load_texture("assets/player/player_08.png").await.unwrap(),

        walk_down_1: load_texture("assets/player/player_04.png").await.unwrap(),
        walk_down_2: load_texture("assets/player/player_05.png").await.unwrap(),

        walk_left_1: load_texture("assets/player/player_19.png").await.unwrap(),
        walk_left_2: load_texture("assets/player/player_20.png").await.unwrap(),

        walk_right_1: load_texture("assets/player/player_16.png").await.unwrap(),
        walk_right_2: load_texture("assets/player/player_17.png").await.unwrap(),
    };

    for texture in [
        &player_textures.idle_up,
        &player_textures.idle_down,
        &player_textures.idle_left,
        &player_textures.idle_right,
        &player_textures.walk_up_1,
        &player_textures.walk_up_2,
        &player_textures.walk_down_1,
        &player_textures.walk_down_2,
        &player_textures.walk_left_1,
        &player_textures.walk_left_2,
        &player_textures.walk_right_1,
        &player_textures.walk_right_2,
    ] {
        texture.set_filter(FilterMode::Nearest);
    }

    let powerup_textures = PowerupSprites {
        speed: load_texture("assets/powerups/shoe_wing.png").await.unwrap(),
        bomb_kick: load_texture("assets/powerups/shoe_bomb.png").await.unwrap(),
        blast_radius: load_texture("assets/powerups/bomb_power.png")
            .await
            .unwrap(),
        bomb_count: load_texture("assets/powerups/bomb_multi.png")
            .await
            .unwrap(),
    };

    for texture in [
        &powerup_textures.speed,
        &powerup_textures.bomb_kick,
        &powerup_textures.blast_radius,
        &powerup_textures.bomb_count,
    ] {
        texture.set_filter(FilterMode::Nearest);
    }

    let bomb_texture = load_texture("assets/bomb.png").await.unwrap();
    bomb_texture.set_filter(FilterMode::Nearest);

    let barrel_texture = load_texture("assets/crate_02.png").await.unwrap();
    barrel_texture.set_filter(FilterMode::Nearest);

    let wall_texture = load_texture("assets/block_01.png").await.unwrap();
    wall_texture.set_filter(FilterMode::Nearest);

    let ground_texture = load_texture("assets/ground_04.png").await.unwrap();
    ground_texture.set_filter(FilterMode::Nearest);

    let sounds = GameSounds {
        bomb_explosion: load_sound("assets/audio/bomb_explosion_000.ogg")
            .await
            .unwrap(),
        bomb_placement: load_sound("assets/audio/bomb_placement_000.ogg")
            .await
            .unwrap(),
        pickup: load_sound("assets/audio/powerup_pickup_000.ogg")
            .await
            .unwrap(),

        step1: load_sound("assets/audio/footstep_concrete_000.ogg")
            .await
            .unwrap(),
        step2: load_sound("assets/audio/footstep_concrete_001.ogg")
            .await
            .unwrap(),
        step3: load_sound("assets/audio/footstep_concrete_002.ogg")
            .await
            .unwrap(),
        step4: load_sound("assets/audio/footstep_concrete_003.ogg")
            .await
            .unwrap(),
    };

    let mut game = Game::new(
        player_textures,
        bomb_texture,
        barrel_texture,
        wall_texture,
        ground_texture,
        powerup_textures,
        sounds,
    );

    loop {
        clear_background(BLACK);

        game.update();
        game.draw();

        next_frame().await;
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Bomberman Rust".to_owned(),
        window_width: GRID_WIDTH as i32 * TILE_SIZE as i32 + 250,
        window_height: GRID_HEIGHT as i32 * TILE_SIZE as i32,
        window_resizable: false,
        ..Default::default()
    }
}
