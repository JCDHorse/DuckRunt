use rand::distr::Distribution;
use rand::{rng, Rng, RngExt};
use sfml::cpp::FBox;
use sfml::graphics::{Color, Image, IntRect, Sprite, Texture, Transformable};
use sfml::SfResult;
use sfml::system::{Clock, Vector2f};
use strum::{EnumCount, EnumIter};
use crate::config::Config;

#[derive(Clone, Copy, EnumCount, EnumIter, PartialEq)]
pub enum DuckDirection {
    UpRight,
    UpLeft,
    Left,
    Right,
    DownRight,
    DownLeft,
}
impl Distribution<DuckDirection> for rand::distr::StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> DuckDirection {
        match rng.random_range(0..(DuckDirection::COUNT - 2)) {
            0 => DuckDirection::UpRight,
            1 => DuckDirection::UpLeft,
            2 => DuckDirection::Left,
            3 => DuckDirection::Right,
            _ => unreachable!()
        }
    }
}
#[derive(Clone, Copy, EnumCount, EnumIter)]
pub enum DuckColor {
    Green,
    Red,
    Blue,
}

impl Distribution<DuckColor> for rand::distr::StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> DuckColor {
        match rng.random_range(0..DuckColor::COUNT) {
            0 => DuckColor::Green,
            1 => DuckColor::Red,
            2 => DuckColor::Blue,
            _ => unreachable!()
        }
    }
}

#[derive(PartialEq, Copy, Clone)]
pub enum DuckState {
    Flying,
    Hit,
    Falling,
    FlewAway,
    Dead,
}

#[derive(Clone, Copy, EnumCount, EnumIter)]
pub enum SpriteLine {
    Lateral,
    Horizontal,
    Touched,
    Falling,
}

type DuckFrames = [[[IntRect; 3]; SpriteLine::COUNT]; DuckColor::COUNT];

pub struct DuckSpriteSheet {
    sheet: FBox<Texture>,
    frames: DuckFrames,
}

static DUCK_SHEET_DATA: &[u8] = include_bytes!("../assets/ducks.png");

fn load_texture_with_colorkey(key: Color) -> SfResult<FBox<Texture>> {
    let mut image = Image::from_memory(DUCK_SHEET_DATA)?;

    // Rend transparents tous les pixels de la couleur clé
    image.create_mask_from_color(key, 0);

    let area = IntRect {
        left: 0,
        top: 0,
        height: image.size().y as i32,
        width: image.size().x as i32,
    };


    Texture::from_image(&image, area)
}


impl DuckSpriteSheet {
    const DUCK_SHEET_BACKGROUND: Color = Color::rgb(163, 239, 165);

    const DUCK_W: i32 = 38;
    const DUCK_H: i32 = 42;


    pub fn new() -> SfResult<Self> {
        let texture = load_texture_with_colorkey(Self::DUCK_SHEET_BACKGROUND)?;
        let mut frames: DuckFrames = [[[IntRect::default(); 3]; SpriteLine::COUNT]; DuckColor::COUNT];

        for i in 0..DuckColor::COUNT as usize {
            for j in 0..SpriteLine::COUNT as usize {
                let y = i as i32 * (SpriteLine::COUNT as i32 * Self::DUCK_H)
                    + j as i32 * Self::DUCK_H;

                for k in 0..3 {
                    let x = k * Self::DUCK_W;
                    frames[i][j][k as usize] = IntRect { left: x, top: y, width: Self::DUCK_W, height: Self::DUCK_H };
                }

            }
        }

        Ok(Self { sheet: texture, frames })
    }


    pub fn get_rect(&self, duck: &Duck) -> IntRect {
        self.frames[duck.color as usize][duck.current_sprite_line() as usize][duck.frame]
    }

    pub fn get_texture(&self) -> &FBox<Texture> {
        &self.sheet
    }
}


pub struct Duck {
    pub position: Vector2f,
    pub frame: usize,
    pub direction: DuckDirection,
    pub speed: f32,
    pub frame_timer: f32,
    pub color: DuckColor,
    pub state: DuckState,
    pub state_timer: f32,
    pub zigzag_phase: f32,
}



impl Duck {

    pub fn new_duck(position: Vector2f, color: DuckColor, direction: DuckDirection, speed: f32) -> Self {
        Self {
            position,
            frame: 0,
            direction,
            speed,
            frame_timer: 0.0,
            color,
            state: DuckState::Flying,
            state_timer: 0.0,
            zigzag_phase: 0.0,
        }
    }

    pub fn contains(&self, point: Vector2f, scale: f32, radius: f32) -> bool {
        let trigger: f32 = radius * scale;
        let dx = point.x - self.position.x;
        let dy = point.y - self.position.y;

        let distance2 = dx * dx + dy * dy;

        distance2 < (trigger * trigger)
    }

    pub fn random_duck(config: &Config) -> Self {
        let spawns: &[(Vector2f, DuckDirection)] = &[
            (Vector2f::new(config.screen_width as f32 , config.screen_height as f32 / 2.0), DuckDirection::Left),
            (Vector2f::new(0.0, config.screen_height as f32 / 2.0), DuckDirection::Right),
            (Vector2f::new(0.0, config.screen_height as f32), DuckDirection::UpRight),
            (Vector2f::new(config.screen_width as f32, config.screen_height as f32), DuckDirection::UpLeft),
        ];

        let random_color: DuckColor = rng().random();
        let spawn_len = spawns.len();
        let random_spawn_id = rng().random_range(0..spawn_len);
        let (spawn, direction) = spawns[random_spawn_id];
        let random_speed = rng().random_range(config.speed_min..=config.speed_max);

        Self {
            color: random_color,
            direction,
            state: DuckState::Flying,
            state_timer: 0.0,
            position: spawn,
            frame: 0,
            speed: random_speed,
            frame_timer: 0.0,
            zigzag_phase: 0.0,
        }

    }

    pub fn state_update(&mut self, dt: f32, config: &Config) {
        match self.state {
            DuckState::Flying => {
                let zigzag_mag = config.zigzag_amp * (config.zigzag_freq * self.zigzag_phase).sin();

                match self.direction {
                    DuckDirection::UpRight => {
                        self.position.x += self.speed * dt;
                        self.position.y -= self.speed * dt;
                    }
                    DuckDirection::UpLeft => {
                        self.position.x -= self.speed * dt;
                        self.position.y -= self.speed * dt;
                    }
                    DuckDirection::Left => {
                        self.position.x -= self.speed * dt;
                        self.position.y += zigzag_mag * dt;
                    }
                    DuckDirection::Right => {
                        self.position.x += self.speed * dt;
                        self.position.y += zigzag_mag * dt;
                    }
                    DuckDirection::DownLeft => {
                        self.position.y += self.speed * dt;
                        self.position.x -= self.speed * dt;
                    }
                    DuckDirection::DownRight => {
                        self.position.y += self.speed * dt;
                        self.position.x -= self.speed * dt;
                    }
                }
                if self.position.y > config.screen_height as f32
                    || self.position.x > config.screen_width as f32
                    || self.position.x < 0.0 {
                    self.state = DuckState::FlewAway;
                }
            }
            DuckState::Hit => {
                self.state_timer += dt;
                if (self.state_timer > 0.5) {
                    self.state = DuckState::Falling;
                }
            }
            DuckState::Falling => {
                self.position.y += config.falling_speed * dt;
                if (self.position.y > config.screen_height as f32) {
                    self.state = DuckState::Dead;
                }
                self.frame = match self.direction {
                    DuckDirection::UpRight | DuckDirection::DownRight | DuckDirection::Right=> { 1 }
                    DuckDirection::UpLeft | DuckDirection::DownLeft | DuckDirection::Left => { 0 }
                }
            }
            DuckState::Dead | DuckState::FlewAway => {}
        }

    }

    pub fn current_sprite_line(&self) -> SpriteLine {
        let mut sprite_line = match self.direction {
            DuckDirection::UpLeft => SpriteLine::Lateral,
            DuckDirection::UpRight => SpriteLine::Lateral,
            DuckDirection::Left => SpriteLine::Horizontal,
            DuckDirection::Right => SpriteLine::Horizontal,
            DuckDirection::DownLeft => SpriteLine::Lateral,
            DuckDirection::DownRight => SpriteLine::Lateral,
        };
        if self.state == DuckState::Hit {
            sprite_line =  SpriteLine::Touched;
        }
        else if self.state == DuckState::Falling {
            sprite_line =  SpriteLine::Falling;
        }
        sprite_line
    }

    pub fn update(&mut self, dt: f32, config: &Config) {
        self.state_update(dt, config);

        // Frame
        if self.state == DuckState::Flying {
            self.frame_timer += dt;
            self.zigzag_phase += dt;
            if self.frame_timer >= config.frame_fps_inv {
                self.frame_timer -= config.frame_fps_inv;
                self.frame = (self.frame + 1) % 3;
            }
        }
    }

}