//! Keys, and what moves about in the panels. Controllers are in src/pads.rs.

use crate::play::Act;
use macroquad::prelude::*;

/// The keys for each thing the crane can do.
pub fn keys(act: Act) -> &'static [KeyCode] {
    match act {
        Act::Left => &[KeyCode::Left, KeyCode::A],
        Act::Right => &[KeyCode::Right, KeyCode::D],
        Act::Down => &[KeyCode::Down, KeyCode::S],
        Act::Drop => &[KeyCode::Space],
        Act::Turn => &[KeyCode::Up, KeyCode::W, KeyCode::X],
        Act::TurnBack => &[KeyCode::Z],
        Act::Throw => &[KeyCode::C],
    }
}

/// Moving about in the panels.
#[derive(Clone, Copy, Default, Debug)]
pub struct Menu {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    pub back: bool,
}

impl Menu {
    pub fn any(&self) -> bool {
        self.up || self.down || self.left || self.right || self.confirm || self.back
    }
}

pub fn keyboard_menu() -> Menu {
    let pressed = |keys: &[KeyCode]| keys.iter().any(|k| is_key_pressed(*k));
    Menu {
        up: pressed(&[KeyCode::Up]),
        down: pressed(&[KeyCode::Down]),
        left: pressed(&[KeyCode::Left]),
        right: pressed(&[KeyCode::Right]),
        confirm: pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]),
        back: pressed(&[KeyCode::Escape, KeyCode::Backspace, KeyCode::Back]),
    }
}
