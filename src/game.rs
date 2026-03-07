use rand::RngExt;
use sfml::graphics::{Color, Font, IntRect, RenderTarget, RenderWindow, Sprite, Text, Texture, Transformable};
use sfml::{window, SfResult};
use sfml::cpp::FBox;
use sfml::system::{Clock, Vector2, Vector2f};
use sfml::window::{Event, Key};
use sfml::window::mouse::Button;
use crate::config::Config;
use crate::duck::{Duck, DuckColor, DuckDirection, DuckSpriteSheet, DuckState};
use crate::duck::DuckDirection::{Left, UpLeft};
use crate::duck::DuckState::{Flying, Hit};

pub struct Game {
    width: u32,
    height: u32,
    lives: u8,
    scale: f32,
    window: FBox<RenderWindow>,
    sheet: DuckSpriteSheet,
    ducks: Vec<Duck>,
    score: u32,
    clock: FBox<Clock>,
}

impl Game {
    pub fn new(window: FBox<RenderWindow>, sheet: DuckSpriteSheet) -> SfResult<Self> {
        Ok(Self {
            lives: 5,
            width: window.size().x,
            height: window.size().y,
            scale: 1.5,
            window,
            sheet,
            ducks: Vec::new(),
            score: 0,
            clock: Clock::start()?
        })
    }

    pub fn draw_ducks(&mut self) -> () {
        for duck in &self.ducks {
            let mut sprite = Sprite::with_texture(&self.sheet.get_texture());
            sprite.set_texture_rect(self.sheet.get_rect(duck));
            let bounds = sprite.local_bounds();
            sprite.set_origin(Vector2f { x: bounds.width / 2.0, y: bounds.height / 2.0 });
            sprite.set_position(duck.position);
            let duck_scale = 2.0;
            if duck.direction == Left || duck.direction == UpLeft {
                sprite.set_scale(Vector2f::new(-self.scale, self.scale));
            } else {
                sprite.set_scale(Vector2f::new(self.scale, self.scale));
            }
            self.window.draw(&mut sprite);

        }
    }

    pub fn game_loop(&mut self, config: &Config) -> SfResult<()> {
        static BACKGROUND_DATA: &[u8] = include_bytes!("../assets/back.png");
        static FONT_DATA: &[u8] = include_bytes!("../assets/font.ttf");
        let mut background = Texture::new()?;
        background.load_from_memory(BACKGROUND_DATA, IntRect {
            left: 0,
            top: 0,
            width: config.screen_width as i32,
            height: config.screen_height as i32,
        })?;
        let backsprite = Sprite::with_texture(&background);
        let mut font = Font::new()?;
        font.load_from_memory_static(FONT_DATA)?;

        let mut score_txt = Text::new(self.score.to_string().as_str(), &font, 25);
        score_txt.set_fill_color(Color::WHITE);
        score_txt.set_position(Vector2f::new(self.width as f32 / 3.0, self.height as f32 - 40.0));

        let mut live_txt = Text::new(self.lives.to_string().as_str(), &font, 25);
        live_txt.set_fill_color(Color::WHITE);
        live_txt.set_position(Vector2f::new(self.width as f32 / 4.0, self.height as f32 - 40.0));

        while self.window.is_open() {
            while let Some(event) = self.window.poll_event() {
                match event {
                    window::Event::Closed | window::Event::KeyPressed { code: Key::Escape, .. } => {
                        self.window.close();
                    }
                    Event::MouseButtonPressed { button: Button::Left, x, y } => {
                        let click_pos = Vector2f {x: x as f32, y: y as f32};
                        self.shoot(click_pos, config);
                    }
                    Event::KeyPressed { code: Key::Space, .. } => {
                        if self.lives == 0 {
                            self.lives = 5;
                            self.score = 0;
                            self.ducks.clear();
                        }
                    }
                    _ => {}
                }
            }

            let dt = self.clock.restart().as_seconds();

            score_txt.set_string(self.score.to_string().as_str());
            live_txt.set_string(self.lives.to_string().as_str());

            if self.lives == 0 {
                continue;
            }


            // Always 3 ducks
            if self.ducks.len() < 3 {
                self.ducks.push(Duck::random_duck(config));
            }

            for duck in &mut self.ducks {
                duck.update(dt, &config);
            }

            for duck in self.ducks.iter() {
                if duck.state == DuckState::Dead {
                    self.score += 100;
                    println!("score: {}", self.score);
                }
                if duck.state == DuckState::FlewAway {
                    if self.lives > 0 {
                        self.lives -= 1;
                        println!("lives: {}", self.lives);
                    }
                    if self.lives == 0 {
                        println!("Game over!");
                        score_txt.set_string("Game Over!");
                    }
                }
            }

            self.ducks.retain(|d| d.state != DuckState::Dead && d.state != DuckState::FlewAway);


            self.window.clear(Color::BLACK);

            self.window.draw(&backsprite);

            self.draw_ducks();
            self.window.draw(&score_txt);
            self.window.draw(&live_txt);

            self.window.display();

        }

        Ok(())
    }

    fn shoot(&mut self, pos: Vector2f, config: &Config) {
        for duck in &mut self.ducks {
            if duck.contains(pos, self.scale, config.hitbox_radius) && duck.state == Flying {
                duck.state = Hit;
                duck.state_timer = 0.0;
                break;
            }
        }

    }
}