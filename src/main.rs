use sfml::graphics::{Color, RenderTarget, RenderWindow};
use sfml::SfResult;
use sfml::system::{Clock, Vector2f};
use sfml::window::{Event, Key, Style};
use sfml::window::mouse::Button;
use crate::config::Config;
use crate::duck::{Duck, DuckColor, DuckDirection, DuckSpriteSheet, DuckState};
use crate::duck::DuckState::Hit;
use crate::game::Game;

mod duck;
mod game;
mod config;

fn main() -> SfResult<()> {
    let config = Config::default();
    let mut window = RenderWindow::new(
        (config.screen_width, config.screen_height),
        "Duck Hunt",
        Style::CLOSE,
        &Default::default(),
    )?;

    window.set_framerate_limit(60);
    let sheet = DuckSpriteSheet::new()?;

    let mut clock = Clock::start()?;
    let mut game = Game::new(window, sheet)?;
    game.game_loop(&config)?;


    Ok(())
}
