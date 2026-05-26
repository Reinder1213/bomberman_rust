use macroquad::prelude::*;

use crate::TILE_SIZE;
use crate::barrel::Barrel;
use crate::powerup::PowerupKind;
use crate::wall::Wall;

#[derive(Clone, Copy, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub struct PlayerSprites {
    pub idle_up: Texture2D,
    pub idle_down: Texture2D,
    pub idle_left: Texture2D,
    pub idle_right: Texture2D,
    pub walk_up_1: Texture2D,
    pub walk_up_2: Texture2D,
    pub walk_down_1: Texture2D,
    pub walk_down_2: Texture2D,
    pub walk_left_1: Texture2D,
    pub walk_left_2: Texture2D,
    pub walk_right_1: Texture2D,
    pub walk_right_2: Texture2D,
}

pub struct Player {
    // movement
    pub position: Vec2,
    pub size: f32,
    pub speed: f32,
    pub facing: Direction,
    pub moving: bool,
    // gameplay stats
    pub health: i32,
    pub max_bombs: usize,
    pub bomb_radius: i32,
    pub can_kick_bombs: bool,
    pub invunarability_timer: f32,
    // runtime state
    pub alive: bool,
    pub animation_timer: f32,
    // audio
    pub footstep_timer: f32,
    pub footstep_interval: f32,
}

impl Player {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            position: vec2(x, y),
            size: TILE_SIZE - 4.0,
            speed: 200.0,
            health: 3,
            max_bombs: 1,
            bomb_radius: 2,
            can_kick_bombs: false,
            invunarability_timer: 0.0,
            alive: true,
            facing: Direction::Down,
            moving: false,
            animation_timer: 0.0,
            footstep_timer: 0.0,
            footstep_interval: 0.22,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.position.x, self.position.y, self.size, self.size)
    }

    pub fn update(&mut self, walls: &[Wall], barrels: &[Barrel]) {
        if !self.alive {
            return;
        }

        let delta = get_frame_time();
        let mut new_x = self.position.x;
        let mut new_y = self.position.y;
        let old_position = self.position;

        if is_key_down(KeyCode::W) {
            self.facing = Direction::Up;
            new_y -= self.speed * delta;
        }
        if is_key_down(KeyCode::S) {
            self.facing = Direction::Down;
            new_y += self.speed * delta;
        }
        if is_key_down(KeyCode::A) {
            self.facing = Direction::Left;
            new_x -= self.speed * delta;
        }
        if is_key_down(KeyCode::D) {
            self.facing = Direction::Right;
            new_x += self.speed * delta;
        }

        let x_rect = Rect::new(new_x, self.position.y, self.size, self.size);

        let y_rect = Rect::new(self.position.x, new_y, self.size, self.size);

        let mut collision_x = false;
        let mut collision_y = false;

        for wall in walls {
            if x_rect.overlaps(&wall.rect()) {
                collision_x = true;
            }
            if y_rect.overlaps(&wall.rect()) {
                collision_y = true;
            }
            if collision_x && collision_y {
                break;
            }
        }

        for barrel in barrels {
            if x_rect.overlaps(&barrel.rect()) {
                collision_x = true;
            }
            if y_rect.overlaps(&barrel.rect()) {
                collision_y = true;
            }
            if collision_x && collision_y {
                break;
            }
        }

        if !collision_x {
            self.position.x = x_rect.x;
        }
        if !collision_y {
            self.position.y = y_rect.y;
        }

        let screen_w = screen_width();
        let screen_h = screen_height();

        self.position.x = self.position.x.clamp(0.0, screen_w - self.size);
        self.position.y = self.position.y.clamp(0.0, screen_h - self.size);

        self.moving = self.position != old_position;

        if self.moving {
            let base_speed = 200.0;
            let animation_speed = 3.0 * (self.speed / base_speed);
            self.animation_timer += get_frame_time() * animation_speed;
        } else {
            self.animation_timer = 0.0;
        }

        if self.invunarability_timer > 0.0 {
            self.invunarability_timer = self.invunarability_timer - delta;

            if self.invunarability_timer < 0.0 {
                self.invunarability_timer = 0.0;
            }
        }
    }

    pub fn damage(&mut self, invunarability_timer: f32) {
        self.health = self.health - 1;
        self.invunarability_timer = invunarability_timer;

        if self.health <= 0 {
            self.health = 0;
            self.alive = false;
        }
    }

    pub fn get_powerup(&mut self, powerup_kind: PowerupKind) {
        match powerup_kind {
            PowerupKind::BombCount => self.max_bombs = self.max_bombs + 1,
            PowerupKind::BlastRadius => self.bomb_radius = self.bomb_radius + 1,
            PowerupKind::Speed => self.speed = self.speed + 50.0,
            PowerupKind::BombKick => self.can_kick_bombs = true,
        }
    }

    pub fn should_play_footstep(&mut self) -> bool {
        if !self.moving {
            self.footstep_timer = 0.0;
            return false;
        }

        let delta = get_frame_time();

        self.footstep_timer -= delta;

        if self.footstep_timer <= 0.0 {
            let base_speed = 200.0;
            let speed_factor = base_speed / self.speed;

            self.footstep_timer = self.footstep_interval * speed_factor;
            return true;
        }

        false
    }

    pub fn draw(&self, sprites: &PlayerSprites) {
        let texture = if self.moving {
            let walk_frame = self.animation_timer % 1.0;

            match (&self.facing, walk_frame) {
                (Direction::Up, 0.00..0.25) => &sprites.walk_up_1,
                (Direction::Up, 0.25..0.50) => &sprites.idle_up,
                (Direction::Up, 0.50..0.75) => &sprites.walk_up_2,
                (Direction::Up, 0.75..1.00) => &sprites.idle_up,
                (Direction::Down, 0.00..0.50) => &sprites.walk_down_1,
                (Direction::Down, 0.50..1.00) => &sprites.walk_down_2,
                (Direction::Left, 0.00..0.25) => &sprites.walk_left_1,
                (Direction::Left, 0.25..0.50) => &sprites.idle_left,
                (Direction::Left, 0.50..0.75) => &sprites.walk_left_2,
                (Direction::Left, 0.75..1.00) => &sprites.idle_left,
                (Direction::Right, 0.00..0.25) => &sprites.walk_right_1,
                (Direction::Right, 0.25..0.50) => &sprites.idle_right,
                (Direction::Right, 0.50..0.75) => &sprites.walk_right_2,
                (Direction::Right, 0.75..1.00) => &sprites.idle_right,
                _ => &sprites.idle_down,
            }
        } else {
            match self.facing {
                Direction::Up => &sprites.idle_up,
                Direction::Down => &sprites.idle_down,
                Direction::Left => &sprites.idle_left,
                Direction::Right => &sprites.idle_right,
            }
        };

        let color = if self.invunarability_timer > 0.0 {
            let blink = (get_time() as f32 * 10.0) % 1.0;

            if blink < 0.5 {
                WHITE
            } else {
                Color::new(1.0, 1.0, 1.0, 0.3)
            }
        } else {
            WHITE
        };

        draw_texture_ex(
            texture,
            self.position.x,
            self.position.y,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(self.size, self.size)),
                ..Default::default()
            },
        );

        // for debugging
        draw_rectangle_lines(
            self.position.x,
            self.position.y,
            self.size,
            self.size,
            2.0,
            RED,
        );
    }
}
