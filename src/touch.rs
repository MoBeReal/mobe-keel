//! Playing with the fingers, on a phone or tablet: dragging, tapping and flicking the
//! crate, and the buttons on the screen (src/picture.rs says where they are).

use crate::play::Act;
use crate::ui::Area;
use macroquad::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// Pixels in one of Android's units (a finger's width is about 50 of them), as the bits of
/// an f32. 0 means that there is no touch screen.
static DENSITY: AtomicU32 = AtomicU32::new(0);

pub fn set_density(density: f32) {
    DENSITY.store(density.max(0.5).to_bits(), Ordering::Relaxed);
}

/// Pixels in one of Android's units.
pub fn density() -> f32 {
    match f32::from_bits(DENSITY.load(Ordering::Relaxed)) {
        0.0 => 1.0,
        d => d,
    }
}

/// Is the game played with the fingers?
pub fn on() -> bool {
    cfg!(target_os = "android") || DENSITY.load(Ordering::Relaxed) != 0
}

/// To try the phone's screens out on a computer: KEEL_TOUCH=2 is a screen with density 2,
/// where the mouse is the only finger.
#[cfg(all(debug_assertions, not(target_os = "android")))]
pub fn pretend() {
    if let Some(d) = std::env::var("KEEL_TOUCH").ok().and_then(|d| d.parse().ok()) {
        set_density(d);
    }
}

/// Where the mouse is, for what lights up under it. A finger that's lifted is nowhere.
pub fn pointer() -> Vec2 {
    if on() && !is_mouse_button_down(MouseButton::Left) && !is_mouse_button_pressed(MouseButton::Left) {
        return vec2(-1e4, -1e4);
    }
    mouse_position().into()
}

/// The fingers on the screen: which, whether they have just come or gone, and where.
pub fn touching() -> Vec<(u64, TouchPhase, Vec2)> {
    if cfg!(target_os = "android") {
        return touches().into_iter().map(|t| (t.id, t.phase, t.position)).collect();
    }
    let at = mouse_position().into();
    if is_mouse_button_pressed(MouseButton::Left) {
        vec![(0, TouchPhase::Started, at)]
    } else if is_mouse_button_released(MouseButton::Left) {
        vec![(0, TouchPhase::Ended, at)]
    } else if is_mouse_button_down(MouseButton::Left) {
        vec![(0, TouchPhase::Moved, at)]
    } else {
        Vec::new()
    }
}

/// What the fingers ask for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wish {
    /// A button on the screen goes down, and comes up.
    Press(Act),
    Release(Act),
    /// Something that is done once, with a drag, a tap or a flick.
    Once(Act),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Role {
    Button(Act),
    /// It moves the crate.
    Crate,
    Nothing,
}

struct Finger {
    id: u64,
    role: Role,
    began: Vec2,
    since: f64,
    /// It has moved too far for a tap.
    dragged: bool,
    /// Where the crate last moved with it.
    anchor: Vec2,
    /// Where it was in the last moments.
    trail: Vec<(f64, Vec2)>,
}

/// Where the fingers can do something.
pub struct Reach<'a> {
    pub buttons: &'a [(Act, Area)],
    /// The part of the screen for moving the crate.
    pub field: Area,
    /// The middle of the ship across: a tap to the right of it turns the crate to the right
    /// (clockwise), and one to the left turns it to the left.
    pub middle: f32,
    /// Pixels in one square of the hold, and in one of Android's units.
    pub square: f32,
    pub density: f32,
    /// A crate can be moved: no panel is open.
    pub playing: bool,
}

/// A tap is over in this many seconds, and stays within this many units.
const TAP_TIME: f64 = 0.35;
const TAP_ROOM: f32 = 10.0;
/// A flick moves this many units a second, measured over the last moments, and this far.
const FLICK_SPEED: f32 = 700.0;
const FLICK_TIME: f64 = 0.12;
const FLICK_ROOM: f32 = 28.0;

#[derive(Default)]
pub struct Fingers {
    list: Vec<Finger>,
}

impl Fingers {
    /// Call once per frame, also while nothing can be moved, so that a finger that closes
    /// a panel isn't taken for a tap on the ship.
    pub fn update(&mut self, now: f64, touches: &[(u64, TouchPhase, Vec2)], r: &Reach) -> Vec<Wish> {
        let mut out = Vec::new();
        for i in (0..self.list.len()).rev() {
            if !touches.iter().any(|t| t.0 == self.list[i].id) {
                let gone = self.list.remove(i);
                out.extend(gone.let_go());
            }
        }
        for &(id, phase, at) in touches {
            let known = self.list.iter().position(|f| f.id == id);
            // The same number can be used again for the next finger.
            let known = match known {
                Some(i) if phase == TouchPhase::Started => {
                    out.extend(self.list.remove(i).let_go());
                    None
                }
                other => other,
            };
            let i = known.unwrap_or_else(|| {
                self.list.push(Finger::new(id, now, at, r));
                if let Role::Button(act) = self.list[self.list.len() - 1].role {
                    out.push(Wish::Press(act));
                }
                self.list.len() - 1
            });
            let f = &mut self.list[i];
            if !r.playing {
                f.role = Role::Nothing;
            }
            f.moved(now, at, r, &mut out);
            if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                let f = self.list.remove(i);
                if phase == TouchPhase::Ended {
                    out.extend(f.lifted(now, at, r));
                }
                out.extend(f.let_go());
            }
        }
        out
    }

    /// The crate has landed: a finger that was moving it doesn't move the next one.
    pub fn landed(&mut self) {
        for f in &mut self.list {
            if f.role == Role::Crate {
                f.role = Role::Nothing;
            }
        }
    }

    /// Is a button on the screen held?
    pub fn holds(&self, act: Act) -> bool {
        self.list.iter().any(|f| f.role == Role::Button(act))
    }
}

impl Finger {
    fn new(id: u64, now: f64, at: Vec2, r: &Reach) -> Finger {
        // Near a button is good enough.
        let button = r.buttons.iter().find(|(_, a)| a.grown(4.0 * r.density).contains(at));
        let role = match button {
            _ if !r.playing => Role::Nothing,
            Some((act, _)) => Role::Button(*act),
            None if r.field.contains(at) => Role::Crate,
            None => Role::Nothing,
        };
        Finger { id, role, began: at, since: now, dragged: false, anchor: at, trail: Vec::new() }
    }

    fn moved(&mut self, now: f64, at: Vec2, r: &Reach, out: &mut Vec<Wish>) {
        self.trail.retain(|(t, _)| now - t <= FLICK_TIME);
        self.trail.push((now, at));
        self.dragged |= at.distance(self.began) > TAP_ROOM * r.density;
        if self.role != Role::Crate {
            return;
        }
        // The crate goes as far as the finger does. A step one way starts the other way
        // afresh, so that a drag that isn't quite straight doesn't lower the crate.
        while (at.x - self.anchor.x).abs() >= r.square {
            let d = (at.x - self.anchor.x).signum();
            out.push(Wish::Once(if d > 0.0 { Act::Right } else { Act::Left }));
            self.anchor = vec2(self.anchor.x + d * r.square, at.y);
        }
        self.anchor.y = self.anchor.y.min(at.y);
        while at.y - self.anchor.y >= r.square {
            out.push(Wish::Once(Act::Down));
            self.anchor = vec2(at.x, self.anchor.y + r.square);
        }
    }

    /// What it meant, now that it's lifted.
    fn lifted(&self, now: f64, at: Vec2, r: &Reach) -> Option<Wish> {
        if self.role != Role::Crate {
            return None;
        }
        if !self.dragged {
            let turn = if self.began.x < r.middle { Act::TurnBack } else { Act::Turn };
            return (now - self.since < TAP_TIME).then_some(Wish::Once(turn));
        }
        let (then, from) = self.trail.first().copied().unwrap_or((self.since, self.began));
        let way = at - from;
        let speed = way.y / ((now - then) as f32).max(1.0 / 120.0);
        let flick = speed > FLICK_SPEED * r.density
            && way.y > 1.5 * way.x.abs()
            && at.y - self.began.y > FLICK_ROOM * r.density;
        flick.then_some(Wish::Once(Act::Drop))
    }

    fn let_go(self) -> Option<Wish> {
        match self.role {
            Role::Button(act) => Some(Wish::Release(act)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TouchPhase::{Ended, Moved, Started};

    const BUTTONS: [(Act, Area); 1] = [(Act::Left, Area { x: 0.0, y: 700.0, w: 60.0, h: 60.0 })];

    fn reach(playing: bool) -> Reach<'static> {
        let field = Area { x: 0.0, y: 100.0, w: 400.0, h: 700.0 };
        Reach { buttons: &BUTTONS, field, middle: 180.0, square: 20.0, density: 1.0, playing }
    }

    /// One finger's way over the screen, a 60th of a second at a time.
    fn drag(way: &[(f32, f32)]) -> Vec<Wish> {
        let mut f = Fingers::default();
        let last = way.len() - 1;
        let mut out = Vec::new();
        for (i, &(x, y)) in way.iter().enumerate() {
            let phase = if i == 0 { Started } else { Moved };
            out.extend(f.update(i as f64 / 60.0, &[(0, phase, vec2(x, y))], &reach(true)));
        }
        let (x, y) = way[last];
        out.extend(f.update((last + 1) as f64 / 60.0, &[(0, Ended, vec2(x, y))], &reach(true)));
        assert!(f.list.is_empty());
        out
    }

    #[test]
    fn a_tap_turns_the_way_of_its_side() {
        assert_eq!(drag(&[(181.0, 400.0)]), [Wish::Once(Act::Turn)]);
        assert_eq!(drag(&[(179.0, 400.0)]), [Wish::Once(Act::TurnBack)]);
        // Where the finger came down counts, not where it slipped to.
        assert_eq!(drag(&[(178.0, 400.0), (184.0, 400.0)]), [Wish::Once(Act::TurnBack)]);
    }

    #[test]
    fn a_tap_turns() {
        assert_eq!(drag(&[(200.0, 400.0), (203.0, 402.0)]), [Wish::Once(Act::Turn)]);
        // On a slow phone, a tap can come and go between two frames.
        let mut f = Fingers::default();
        let tap = [(0, Ended, vec2(200.0, 400.0))];
        assert_eq!(f.update(0.0, &tap, &reach(true)), [Wish::Once(Act::Turn)]);
        // A finger that rests on the screen for a while doesn't.
        let still = vec![(200.0, 400.0); 40];
        assert_eq!(drag(&still), []);
    }

    #[test]
    fn a_drag_moves_as_far_as_the_finger() {
        let right: Vec<_> = (0..=65).map(|i| (100.0 + i as f32, 400.0 + 0.2 * i as f32)).collect();
        assert_eq!(drag(&right), [Wish::Once(Act::Right); 3]);
        let left: Vec<_> = (0..=45).map(|i| (300.0 - i as f32, 400.0)).collect();
        assert_eq!(drag(&left), [Wish::Once(Act::Left); 2]);
        let down: Vec<_> = (0..=45).map(|i| (300.0, 300.0 + i as f32)).collect();
        assert_eq!(drag(&down), [Wish::Once(Act::Down); 2]);
    }

    #[test]
    fn a_flick_lets_go() {
        let flick: Vec<_> = (0..=6).map(|i| (200.0, 300.0 + 20.0 * i as f32)).collect();
        assert_eq!(drag(&flick).last(), Some(&Wish::Once(Act::Drop)));
        let up: Vec<_> = (0..=6).map(|i| (200.0, 500.0 - 20.0 * i as f32)).collect();
        assert_eq!(drag(&up), []);
    }

    #[test]
    fn buttons_are_held_beside_another_finger() {
        let mut f = Fingers::default();
        let (thumb, other) = (vec2(30.0, 730.0), vec2(300.0, 300.0));
        assert_eq!(f.update(0.0, &[(0, Started, thumb)], &reach(true)), [Wish::Press(Act::Left)]);
        assert!(f.holds(Act::Left));
        assert_eq!(f.update(0.1, &[(0, Moved, thumb), (1, Started, other)], &reach(true)), []);
        let tapped = f.update(0.2, &[(0, Moved, thumb), (1, Ended, other)], &reach(true));
        assert_eq!(tapped, [Wish::Once(Act::Turn)]);
        assert_eq!(f.update(0.3, &[(0, Ended, thumb)], &reach(true)), [Wish::Release(Act::Left)]);
    }

    #[test]
    fn closing_a_panel_is_not_a_tap_on_the_ship() {
        let mut f = Fingers::default();
        let at = vec2(200.0, 400.0);
        assert_eq!(f.update(0.0, &[(0, Started, at)], &reach(false)), []);
        assert_eq!(f.update(0.1, &[(0, Ended, at)], &reach(true)), []);
    }

    #[test]
    fn a_landed_crate_ends_the_drag() {
        let mut f = Fingers::default();
        f.update(0.0, &[(0, Started, vec2(200.0, 300.0))], &reach(true));
        f.landed();
        assert_eq!(f.update(0.1, &[(0, Moved, vec2(200.0, 500.0))], &reach(true)), []);
        assert_eq!(f.update(0.2, &[(0, Ended, vec2(200.0, 600.0))], &reach(true)), []);
    }
}
