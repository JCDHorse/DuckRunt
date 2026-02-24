use rand::RngExt;
use sfml::graphics::{Color, RenderTarget, RenderWindow, Sprite, Transformable};
use sfml::{window, SfResult};
use sfml::cpp::FBox;
use sfml::system::{Clock, Vector2, Vector2f};
use sfml::window::{Event, Key};
use sfml::window::mouse::Button;
use crate::duck::{Duck, DuckColor, DuckDirection, DuckSpriteSheet, DuckState};
use crate::duck::DuckDirection::{Left, UpLeft};
use crate::duck::DuckState::{Flying, Hit};

pub struct Game {
    width: u32,
    height: u32,
    lives: u8,
    window: FBox<RenderWindow>,
    sheet: DuckSpriteSheet,
    ducks: Vec<Duck>,
    score: u32,
    clock: FBox<Clock>,
}

impl Game {
    pub fn new(window: FBox<RenderWindow>, sheet: DuckSpriteSheet) -> SfResult<Self> {
        Ok(Self { lives: 5, width: 800, height: 600, window, sheet, ducks: Vec::new(), score: 0, clock: Clock::start()? })
    }

    pub fn game_loop(&mut self) -> SfResult<()> {
        while self.window.is_open() {
            while let Some(event) = self.window.poll_event() {
                match event {
                    window::Event::Closed | window::Event::KeyPressed { code: Key::Escape, .. } => {
                        self.window.close();
                    }
                    Event::MouseButtonPressed { button: Button::Left, x, y } => {
                        let click_pos = Vector2f {x: x as f32, y: y as f32};
                        self.shoot(click_pos);
                    }
                    _ => {}
                }
            }

            let dt = self.clock.restart().as_seconds();

            if self.lives == 0 {
                continue;
            }


            if self.ducks.len() < 3 {
                self.ducks.push(Duck::random_duck());
            }

            self.window.clear(Color::BLACK);
            for duck in &mut self.ducks {
                duck.update(dt);
            }

            for duck in self.ducks.iter() {
                if duck.state == DuckState::Dead {
                    self.score += 100;
                    println!("score: {}", self.score);
                }
                if duck.state == DuckState::FlewAway {
                    if self.lives > 0 {
                        self.lives -= 1;
                    }
                    if self.lives == 0 {
                        println!("Game over!");
                    }
                }
            }

            let ducks = &mut self.ducks;

            ducks.retain(|d| d.state != DuckState::Dead && d.state != DuckState::FlewAway);

            for duck in ducks {
                let mut sprite = Sprite::with_texture(&self.sheet.get_texture());
                sprite.set_texture_rect(self.sheet.get_rect(duck));
                sprite.set_position(duck.position);
                if duck.direction == Left || duck.direction == UpLeft {
                    sprite.set_scale(Vector2f::new(-1.0, 1.0));
                }
                self.window.draw(&mut sprite);
            }

            self.window.display();

        }

        Ok(())
    }

    fn shoot(&mut self, pos: Vector2f) {
        for duck in &mut self.ducks {
            if duck.contains(pos) && duck.state == Flying {
                duck.state = Hit;
                duck.state_timer = 0.0;
                break;
            }
        }

    }
}