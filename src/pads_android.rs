//! No controllers on Android yet: the library for them doesn't work there.

use crate::input::Menu;
use crate::play::Act;

pub struct Pads;

impl Pads {
    pub fn new() -> Pads {
        Pads
    }

    pub fn poll(&mut self) {}

    pub fn is_connected(&self) -> bool {
        false
    }

    pub fn touched(&self) -> bool {
        false
    }

    pub fn pressed(&self, _act: Act) -> bool {
        false
    }

    pub fn released(&self, _act: Act) -> bool {
        false
    }

    pub fn start(&self) -> bool {
        false
    }

    pub fn menu(&self) -> Menu {
        Menu::default()
    }

    pub fn scroll(&self) -> f32 {
        0.0
    }

    pub fn rumble(&mut self, _strength: f32, _ms: u32) {}
}
