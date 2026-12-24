//! Keys and controllers. The controller code comes from MoBe Tetris.

use crate::play::Act;
use gilrs::ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Repeat, Replay, Ticks};
use gilrs::{Axis, Button, GamepadId, Gilrs};
use macroquad::prelude::*;
use std::collections::HashMap;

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
        back: pressed(&[KeyCode::Escape, KeyCode::Backspace]),
    }
}

/// The controller inputs the game knows about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pad {
    Left,
    Right,
    Down,
    DownFar, // the stick pushed right down, or the direction pad
    Up,
    UpOnly, // the direction pad only: a stick is too easily knocked
    South,
    East,
    North,
    West,
    ShoulderLeft,
    ShoulderRight,
    Start,
}

const INPUTS: usize = Pad::Start as usize + 1;

/// The controller inputs for each thing the crane can do.
fn pad_inputs(act: Act) -> &'static [Pad] {
    match act {
        Act::Left => &[Pad::Left],
        Act::Right => &[Pad::Right],
        Act::Down => &[Pad::DownFar],
        Act::Drop => &[Pad::UpOnly, Pad::North],
        Act::Turn => &[Pad::South, Pad::ShoulderRight],
        Act::TurnBack => &[Pad::East, Pad::ShoulderLeft],
        Act::Throw => &[Pad::West],
    }
}

type Inputs = [bool; INPUTS];

pub struct Pads {
    gilrs: Option<Gilrs>,
    before: HashMap<GamepadId, Inputs>,
    /// For all controllers together: what is down, went down, and came up.
    down: Inputs,
    pressed: Inputs,
    released: Inputs,
    connected: Vec<GamepadId>,
    /// Shakes still going, with the time they can be dropped.
    shaking: Vec<(Effect, f64)>,
}

impl Pads {
    pub fn new() -> Pads {
        Pads {
            gilrs: Gilrs::new().ok(),
            before: HashMap::new(),
            down: [false; INPUTS],
            pressed: [false; INPUTS],
            released: [false; INPUTS],
            connected: Vec::new(),
            shaking: Vec::new(),
        }
    }

    /// Read every connected controller. Call once per frame.
    pub fn poll(&mut self) {
        let was_down = self.down;
        self.down = [false; INPUTS];
        self.pressed = [false; INPUTS];
        self.released = [false; INPUTS];
        self.connected.clear();
        let Some(g) = self.gilrs.as_mut() else { return };
        while g.next_event().is_some() {}
        for (id, p) in g.gamepads().filter(|(_, p)| p.is_connected()) {
            let (sx, sy) = (p.value(Axis::LeftStickX), p.value(Axis::LeftStickY));
            let mut now = [false; INPUTS];
            for (input, on) in [
                (Pad::Left, p.is_pressed(Button::DPadLeft) || sx < -0.5),
                (Pad::Right, p.is_pressed(Button::DPadRight) || sx > 0.5),
                (Pad::Down, p.is_pressed(Button::DPadDown) || sy < -0.6),
                (Pad::DownFar, p.is_pressed(Button::DPadDown) || sy < -0.8),
                (Pad::Up, p.is_pressed(Button::DPadUp) || sy > 0.6),
                (Pad::UpOnly, p.is_pressed(Button::DPadUp)),
                (Pad::South, p.is_pressed(Button::South)),
                (Pad::East, p.is_pressed(Button::East)),
                (Pad::North, p.is_pressed(Button::North)),
                (Pad::West, p.is_pressed(Button::West)),
                (Pad::ShoulderLeft, p.is_pressed(Button::LeftTrigger)),
                (Pad::ShoulderRight, p.is_pressed(Button::RightTrigger)),
                (Pad::Start, p.is_pressed(Button::Start)),
            ] {
                now[input as usize] = on;
            }
            // A controller seen for the first time doesn't press anything.
            let before = self.before.insert(id, now).unwrap_or(now);
            for i in 0..INPUTS {
                self.down[i] |= now[i];
                self.pressed[i] |= now[i] && !before[i];
            }
            self.connected.push(id);
        }
        for (i, was) in was_down.into_iter().enumerate() {
            self.released[i] = was && !self.down[i];
        }
    }

    pub fn is_connected(&self) -> bool {
        !self.connected.is_empty()
    }

    /// Something was pressed on a controller.
    pub fn touched(&self) -> bool {
        self.pressed.contains(&true)
    }

    pub fn pressed(&self, act: Act) -> bool {
        pad_inputs(act).iter().any(|p| self.pressed[*p as usize])
    }

    pub fn released(&self, act: Act) -> bool {
        pad_inputs(act).iter().any(|p| self.released[*p as usize])
    }

    pub fn start(&self) -> bool {
        self.pressed[Pad::Start as usize]
    }

    pub fn menu(&self) -> Menu {
        let on = |p: Pad| self.pressed[p as usize];
        Menu {
            up: on(Pad::Up),
            down: on(Pad::Down),
            left: on(Pad::Left),
            right: on(Pad::Right),
            confirm: on(Pad::South),
            back: on(Pad::East),
        }
    }

    /// For scrolling: up (-1) or down (1) held.
    pub fn scroll(&self) -> f32 {
        self.down[Pad::Down as usize] as u8 as f32 - self.down[Pad::Up as usize] as u8 as f32
    }

    /// Shake every controller that can, as strongly as 0.0 to 1.0.
    pub fn rumble(&mut self, strength: f32, ms: u32) {
        let now = get_time();
        self.shaking.retain(|(_, until)| *until > now);
        let Some(g) = self.gilrs.as_mut() else { return };
        let ids: Vec<GamepadId> =
            self.connected.iter().copied().filter(|id| g.gamepad(*id).is_ff_supported()).collect();
        if ids.is_empty() {
            return;
        }
        let play_for = Ticks::from_ms(ms);
        let scheduling = Replay { after: Ticks::from_ms(0), play_for, with_delay: Ticks::from_ms(0) };
        let magnitude = (strength.clamp(0.0, 1.0) * 65535.0) as u16;
        let effect = EffectBuilder::new()
            .add_effect(BaseEffect {
                kind: BaseEffectType::Strong { magnitude },
                scheduling,
                envelope: Default::default(),
            })
            .add_effect(BaseEffect {
                kind: BaseEffectType::Weak { magnitude: magnitude / 2 },
                scheduling,
                envelope: Default::default(),
            })
            .repeat(Repeat::For(play_for))
            .gamepads(&ids)
            .finish(g);
        if let Ok(e) = effect {
            if e.play().is_ok() {
                self.shaking.push((e, now + ms as f64 / 1000.0 + 0.2));
            }
        }
    }
}
