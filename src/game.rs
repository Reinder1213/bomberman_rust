use crate::player::Direction;
use macroquad::audio::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::{
    GRID_HEIGHT, GRID_WIDTH, TILE_SIZE,
    barrel::Barrel,
    bomb::Bomb,
    explosion::Explosion,
    grid::{is_barrel_at_tile, is_wall_at_tile, world_to_tile},
    player::{Player, PlayerSprites},
    powerup::{Powerup, PowerupKind, PowerupSprites},
    sounds::GameSounds,
    wall::Wall,
};

const BOMB_FUSE: f32 = 2.0;
const EXPLOSION_LIFETIME: f32 = 1.0;
const INVULNERABILITY_TIMER: f32 = 2.0;
const BOMB_MOVE_STEP_TIME: f32 = 0.15;

enum GameState {
    Menu,
    Playing,
    GameOver,
}

pub struct Game {
    // game logic
    player: Player,
    walls: Vec<Wall>,
    barrels: Vec<Barrel>,
    bombs: Vec<Bomb>,
    explosions: Vec<Explosion>,
    powerups: Vec<Powerup>,
    // textures
    player_textures: PlayerSprites,
    bomb_texture: Texture2D,
    barrel_texture: Texture2D,
    wall_texture: Texture2D,
    ground_texture: Texture2D,
    powerup_textures: PowerupSprites,
    // ui
    fps_display: i32,
    fps_timer: f32,
    sounds: GameSounds,
    state: GameState,
}

impl Game {
    pub fn new(
        player_textures: PlayerSprites,
        bomb_texture: Texture2D,
        barrel_texture: Texture2D,
        wall_texture: Texture2D,
        ground_texture: Texture2D,
        powerup_textures: PowerupSprites,
        sounds: GameSounds,
    ) -> Self {
        let player = Player::new(TILE_SIZE + 2.0, TILE_SIZE + 2.0);
        let (walls, barrels) = generate_level();

        Self {
            player,
            walls,
            barrels,
            bombs: Vec::new(),
            explosions: Vec::new(),
            powerups: Vec::new(),
            player_textures,
            bomb_texture,
            barrel_texture,
            wall_texture,
            ground_texture,
            powerup_textures,
            fps_display: get_fps(),
            fps_timer: 0.0,
            sounds,
            state: GameState::Menu,
        }
    }

    //---- UPDATE LOGIC ----//

    pub fn update(&mut self) {
        // devide between gamestates
        match self.state {
            GameState::Menu => self.update_menu(),
            GameState::Playing => self.update_playing(),
            GameState::GameOver => self.update_game_over(),
        }
    }

    fn update_playing(&mut self) {
        let delta = get_frame_time();

        self.player.update(&self.walls, &self.barrels);
        if self.player.should_play_footstep() {
            self.play_random_footstep();
        }

        self.handle_bomb_kick();
        self.update_bomb_movement();
        self.handle_bomb_placement();
        self.update_bombs();
        self.update_explosions();
        self.handle_player_explosion_damage();
        self.update_barrels();
        self.handle_player_get_powerup();

        self.fps_timer -= delta;

        if self.fps_timer <= 0.0 {
            self.fps_display = get_fps();
            self.fps_timer = 0.25;
        }

        if !self.player.alive {
            self.state = GameState::GameOver;
        }
    }

    fn update_menu(&mut self) {
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            self.state = GameState::Playing;
        }
    }

    fn update_game_over(&mut self) {
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            self.reset_game();
            self.state = GameState::Playing;
        }
    }

    //---- DRAW LOGIC ----//

    pub fn draw(&self) {
        match self.state {
            GameState::Menu => self.draw_menu(),
            GameState::Playing => self.draw_playing(),
            GameState::GameOver => self.draw_game_over(),
        }
    }

    pub fn draw_playing(&self) {
        self.draw_grid();

        for wall in &self.walls {
            wall.draw(&self.wall_texture);
        }

        for barrel in &self.barrels {
            barrel.draw(&self.barrel_texture);
        }

        let time = get_time();

        for powerup in &self.powerups {
            powerup.draw(&self.powerup_textures);
        }

        for bomb in &self.bombs {
            bomb.draw(&self.bomb_texture, time);
        }

        for explosion in &self.explosions {
            explosion.draw(time);
        }

        self.player.draw(&self.player_textures);

        let debug_x = GRID_WIDTH as f32 * TILE_SIZE + 20.0;

        draw_text(
            &format!("Health: {}", &self.player.health.to_string()),
            debug_x,
            40.0,
            30.0,
            WHITE,
        );
        draw_text(
            &format!(
                "invunarability: {}",
                &self.player.invunarability_timer.to_string()
            ),
            debug_x,
            80.0,
            30.0,
            WHITE,
        );
        draw_text(
            &format!("FPS: {}", &self.fps_display),
            debug_x,
            120.0,
            30.0,
            WHITE,
        );
    }

    fn draw_menu(&self) {
        clear_background(BLACK);

        draw_text("BOMBER RUST", 220.0, 180.0, 60.0, WHITE);
        draw_text("Press ENTER to start", 240.0, 260.0, 32.0, GRAY);
    }

    fn draw_game_over(&self) {
        self.draw_playing();

        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.0, 0.0, 0.0, 0.65),
        );

        draw_text("GAME OVER", 240.0, 220.0, 60.0, RED);
        draw_text("Press ENTER to restart", 220.0, 300.0, 32.0, WHITE);
    }

    fn reset_game(&mut self) {
        self.player = Player::new(TILE_SIZE + 2.0, TILE_SIZE + 2.0);

        self.bombs.clear();
        self.explosions.clear();
        self.powerups.clear();

        let (walls, barrels) = generate_level();

        self.walls = walls;
        self.barrels = barrels;
    }

    fn draw_grid(&self) {
        for y in 0..GRID_HEIGHT {
            for x in 0..GRID_WIDTH {
                draw_texture_ex(
                    &self.ground_texture,
                    x as f32 * TILE_SIZE,
                    y as f32 * TILE_SIZE,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(TILE_SIZE, TILE_SIZE)),
                        ..Default::default()
                    },
                );
                // draw_rectangle_lines(
                //     x as f32 * TILE_SIZE,
                //     y as f32 * TILE_SIZE,
                //     TILE_SIZE,
                //     TILE_SIZE,
                //     1.0,
                //     DARKGRAY,
                // );
            }
        }
    }

    fn handle_bomb_placement(&mut self) {
        if is_key_pressed(KeyCode::Space) {
            let (tile_x, tile_y) = world_to_tile(self.player.position);

            let bomb_already_exists = self
                .bombs
                .iter()
                .any(|bomb| bomb.tile_x == tile_x && bomb.tile_y == tile_y);

            if !bomb_already_exists && self.bombs.len() < self.player.max_bombs {
                play_sound_once(&self.sounds.bomb_placement);

                self.bombs.push(Bomb::new(
                    tile_x,
                    tile_y,
                    BOMB_FUSE,
                    self.player.bomb_radius,
                ));
            }
        }
    }

    fn handle_bomb_kick(&mut self) {
        if !self.player.can_kick_bombs {
            return;
        }

        if !is_key_pressed(KeyCode::Enter) {
            return;
        }

        let player_rect = self.player.rect();
        let facing = self.player.facing;

        for bomb in &mut self.bombs {
            if bomb.is_moving() {
                continue;
            }

            let bomb_rect = Rect::new(
                bomb.tile_x as f32 * TILE_SIZE,
                bomb.tile_y as f32 * TILE_SIZE,
                TILE_SIZE,
                TILE_SIZE,
            );

            if player_rect.overlaps(&bomb_rect) {
                bomb.kick(facing);
                break;
            }
        }
    }

    fn update_bomb_movement(&mut self) {
        let delta = get_frame_time();

        for i in 0..self.bombs.len() {
            let Some(direction) = self.bombs[i].moving_direction else {
                continue;
            };

            self.bombs[i].move_timer -= delta;

            if self.bombs[i].move_timer > 0.0 {
                continue;
            }

            let (dx, dy) = direction_offset(direction);

            let next_x = self.bombs[i].tile_x + dx;
            let next_y = self.bombs[i].tile_y + dy;

            if self.is_bomb_move_blocked(next_x, next_y, i) {
                self.bombs[i].moving_direction = None;
                self.bombs[i].move_timer = 0.0;
            } else {
                self.bombs[i].tile_x = next_x;
                self.bombs[i].tile_y = next_y;
                self.bombs[i].move_timer = BOMB_MOVE_STEP_TIME;
            }
        }
    }

    fn is_bomb_move_blocked(&self, tile_x: i32, tile_y: i32, moving_bomb_index: usize) -> bool {
        let tile = vec2(tile_x as f32, tile_y as f32);

        if is_wall_at_tile(tile, &self.walls) {
            return true;
        }

        if is_barrel_at_tile(tile, &self.barrels) {
            return true;
        }

        self.bombs.iter().enumerate().any(|(index, bomb)| {
            index != moving_bomb_index && bomb.tile_x == tile_x && bomb.tile_y == tile_y
        })
    }

    fn update_bombs(&mut self) {
        for bomb in &mut self.bombs {
            bomb.update();
        }

        let mut spawned_explosions = Vec::new();

        for bomb in &self.bombs {
            if bomb.fuse < 0.0 {
                let tile_x = bomb.tile_x as f32;
                let tile_y = bomb.tile_y as f32;

                let mut affected_tiles = Vec::new();

                affected_tiles.push(vec2(tile_x, tile_y));

                for rad in 1..=bomb.radius {
                    let explosion_pos = vec2(tile_x - rad as f32, tile_y);

                    if is_wall_at_tile(explosion_pos, &self.walls) {
                        break;
                    } else if is_barrel_at_tile(explosion_pos, &self.barrels) {
                        affected_tiles.push(explosion_pos);
                        break;
                    } else {
                        affected_tiles.push(explosion_pos);
                    }
                }

                for rad in 1..=bomb.radius {
                    let explosion_pos = vec2(tile_x + rad as f32, tile_y);

                    if is_wall_at_tile(explosion_pos, &self.walls) {
                        break;
                    } else if is_barrel_at_tile(explosion_pos, &self.barrels) {
                        affected_tiles.push(explosion_pos);
                        break;
                    } else {
                        affected_tiles.push(explosion_pos);
                    }
                }

                for rad in 1..=bomb.radius {
                    let explosion_pos = vec2(tile_x, tile_y - rad as f32);

                    if is_wall_at_tile(explosion_pos, &self.walls) {
                        break;
                    } else if is_barrel_at_tile(explosion_pos, &self.barrels) {
                        affected_tiles.push(explosion_pos);
                        break;
                    } else {
                        affected_tiles.push(explosion_pos);
                    }
                }

                for rad in 1..=bomb.radius {
                    let explosion_pos = vec2(tile_x, tile_y + rad as f32);

                    if is_wall_at_tile(explosion_pos, &self.walls) {
                        break;
                    } else if is_barrel_at_tile(explosion_pos, &self.barrels) {
                        affected_tiles.push(explosion_pos);
                        break;
                    } else {
                        affected_tiles.push(explosion_pos);
                    }
                }

                spawned_explosions.push(Explosion::new(affected_tiles, EXPLOSION_LIFETIME));
                play_sound_once(&self.sounds.bomb_explosion);
            }
        }

        self.explosions.extend(spawned_explosions);

        self.bombs.retain(|bomb| bomb.fuse > 0.0);
    }

    fn update_explosions(&mut self) {
        for explosion in &mut self.explosions {
            explosion.update();
        }

        self.explosions.retain(|explosion| explosion.lifetime > 0.0);
    }

    fn handle_player_explosion_damage(&mut self) {
        for explosion in &mut self.explosions {
            for explosion_tile in &explosion.tiles {
                let explosion_rect = &Rect::new(
                    explosion_tile.x * TILE_SIZE,
                    explosion_tile.y * TILE_SIZE,
                    TILE_SIZE,
                    TILE_SIZE,
                );

                if self.player.rect().overlaps(explosion_rect)
                    && self.player.invunarability_timer <= 0.0
                {
                    self.player.damage(INVULNERABILITY_TIMER);
                    return;
                }
            }
        }
    }

    fn handle_player_get_powerup(&mut self) {
        let powerup_picked_up = self
            .powerups
            .iter()
            .find(|powerup| self.player.rect().overlaps(&powerup.rect()))
            .map(|powerup| powerup.kind);

        if let Some(kind) = powerup_picked_up {
            self.player.get_powerup(kind);

            play_sound_once(&self.sounds.pickup);

            self.powerups
                .retain(|powerup| !self.player.rect().overlaps(&powerup.rect()));
        }

        for powerup in &self.powerups {
            if self.player.rect().overlaps(&powerup.rect()) {
                self.player.get_powerup(powerup.kind);
                break;
            }
        }

        self.powerups
            .retain(|powerup| !self.player.rect().overlaps(&powerup.rect()));
    }

    // fn barrel_hit_by_explosion(barrel: &Barrel, explosions: &[Explosion]) -> bool {
    //     explosions.iter().any(|explosion| {
    //         explosion.tiles.iter().any(|tile| {
    //             barrel.tile_x as f32 == tile.x && barrel.tile_y as f32 == tile.y
    //         })
    //     })
    // }

    fn update_barrels(&mut self) {
        let destroyed_tiles: Vec<(i32, i32)> = self
            .barrels
            .iter()
            .filter(|barrel| {
                self.explosions.iter().any(|explosion| {
                    explosion.tiles.iter().any(|tile| {
                        barrel.tile_x as f32 == tile.x && barrel.tile_y as f32 == tile.y
                    })
                })
            })
            .map(|barrel| (barrel.tile_x, barrel.tile_y))
            .collect();

        for (tile_x, tile_y) in &destroyed_tiles {
            self.maybe_spawn_powerup(*tile_x, *tile_y);
        }

        self.barrels.retain(|barrel| {
            !destroyed_tiles
                .iter()
                .any(|(tile_x, tile_y)| barrel.tile_x == *tile_x && barrel.tile_y == *tile_y)
        });
    }

    fn maybe_spawn_powerup(&mut self, tile_x: i32, tile_y: i32) {
        const POWERUP_DROP_CHANCE_PERCENT: i32 = 50;

        let roll = gen_range(0, 100);

        if roll < POWERUP_DROP_CHANCE_PERCENT {
            let kind_roll = gen_range(0, 4);

            let kind = match kind_roll {
                0 => PowerupKind::Speed,
                1 => PowerupKind::BlastRadius,
                2 => PowerupKind::BombCount,
                3 => PowerupKind::BombKick,
                _ => unreachable!(),
            };

            self.powerups.push(Powerup::new(kind, tile_x, tile_y));
        }
    }

    fn play_random_footstep(&self) {
        let sound = match gen_range(0, 4) {
            0 => &self.sounds.step1,
            1 => &self.sounds.step2,
            2 => &self.sounds.step3,
            3 => &self.sounds.step4,
            _ => unreachable!(),
        };

        play_sound(
            sound,
            PlaySoundParams {
                looped: false,
                volume: 0.25,
            },
        );
    }
}

fn is_border_wall_tile(x: i32, y: i32) -> bool {
    x == 0 || y == 0 || x == GRID_WIDTH - 1 || y == GRID_HEIGHT - 1
}

fn is_inner_wall_tile(x: i32, y: i32) -> bool {
    x > 0 && x < GRID_WIDTH - 1 && y > 0 && y < GRID_HEIGHT - 1 && x % 2 == 0 && y % 2 == 0
}

fn is_spawn_safe_tile(x: i32, y: i32) -> bool {
    (x <= 3 && y == 1)
        || (x == 1 && y <= 3)
        || (x >= GRID_WIDTH - 4 && y == 1)
        || (x == GRID_WIDTH - 2 && y <= 3)
        || (x <= 3 && y == GRID_HEIGHT - 2)
        || (x == 1 && y >= GRID_HEIGHT - 4)
        || (x >= GRID_WIDTH - 4 && y == GRID_HEIGHT - 2)
        || (x == GRID_WIDTH - 2 && y >= GRID_HEIGHT - 4)
}

fn direction_offset(direction: Direction) -> (i32, i32) {
    match direction {
        Direction::Up => (0, -1),
        Direction::Down => (0, 1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    }
}

fn generate_level() -> (Vec<Wall>, Vec<Barrel>) {
    let mut walls = Vec::new();
    let mut barrels = Vec::new();

    for y in 0..GRID_HEIGHT {
        for x in 0..GRID_WIDTH {
            if is_border_wall_tile(x, y) || is_inner_wall_tile(x, y) {
                walls.push(Wall::new(x as f32 * TILE_SIZE, y as f32 * TILE_SIZE));
            } else if is_spawn_safe_tile(x, y) {
                // empty
            } else {
                barrels.push(Barrel::new(x, y));
            }
        }
    }

    (walls, barrels)
}
