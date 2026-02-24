use sfml::graphics::{Color, RenderTarget, RenderWindow};
use sfml::SfResult;
use sfml::system::{Clock, Vector2f};
use sfml::window::{Event, Key, Style};
use sfml::window::mouse::Button;
use crate::duck::{Duck, DuckColor, DuckDirection, DuckSpriteSheet, DuckState};
use crate::duck::DuckState::Hit;
use crate::game::Game;

mod duck;
mod game;

fn main() -> SfResult<()> {
    let mut window = RenderWindow::new(
        (800, 600),
        "Duck Hunt",
        Style::CLOSE,
        &Default::default(),
    )?;

    window.set_framerate_limit(60);
    let sheet = DuckSpriteSheet::new()?;

    let mut clock = Clock::start()?;
    let mut game = Game::new(window, sheet)?;
    game.game_loop()?;


    Ok(())
}
