//! One ship being loaded, second by second: the crane, the fall of a crate, rows being
//! stowed, the swell, and everything that moves only for the eye. The rules themselves
//! are in src/engine.rs. Nothing here draws; src/picture.rs does.

use crate::settings::Repeat;
use crate::sound::Sfx;
use crate::ui::mix;
use mobe_keel::engine::{extent, Cells, Game, Good, Hold, Landing, Mode, Over, Waiting, H, STAND, W};
use std::collections::VecDeque;
use std::f32::consts::PI;

/// How far she can appear to lean while she's still afloat.
const MOST_LEAN: f32 = 1.15;
/// Seconds a crate can rest on something before it is let go.
const SIT: f32 = 0.55;
/// Everything moves in steps no longer than this.
const STEP: f32 = 1.0 / 90.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Left,
    Right,
    Down,
    Drop,
    Turn,
    TurnBack,
    Throw,
}

impl Act {
    pub const ALL: [Act; 7] = [Act::Left, Act::Right, Act::Down, Act::Drop, Act::Turn, Act::TurnBack, Act::Throw];

    fn repeats(self) -> bool {
        matches!(self, Act::Left | Act::Right | Act::Down)
    }
}

/// Things the window has to do something about.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Sound(Sfx),
    Say(String),
    /// Shake the controller: how strongly, and for how many milliseconds.
    Rumble(f32, u32),
    /// A crate has landed and the next one hangs: a good moment to save.
    Landed,
    Over,
}

/// The crate dropping after being let go.
pub struct Fall {
    from: f32,
    to: f32,
    t: f32,
    len: f32,
}

/// Full rows being stowed: square by square, and then the rest comes down.
pub struct Stow {
    pub rows: Vec<usize>,
    pub before: Hold,
    t: f32,
    done: usize,
}

impl Stow {
    /// Seconds between one square and the next.
    fn gap(&self) -> f32 {
        (0.055 / (self.rows.len() as f32).sqrt()).max(0.028)
    }

    fn squares(&self) -> usize {
        self.rows.len() * W
    }

    fn end(&self) -> f32 {
        0.12 + self.squares() as f32 * self.gap() + 0.2
    }

    /// How far the rows above have come down (0 to 1), once every square has gone.
    pub fn settling(&self) -> Option<f32> {
        (self.t > self.end()).then(|| ((self.t - self.end()) / 0.32).min(1.0))
    }

    /// How far gone one square of the full rows is (0 to 1).
    pub fn gone(&self, x: usize, y: usize) -> f32 {
        let Some(r) = self.rows.iter().position(|&row| row == y) else { return 0.0 };
        ((self.t - 0.12 - (r * W + x) as f32 * self.gap()) / 0.2).clamp(0.0, 1.0)
    }

    /// The row a square was in before the full rows went.
    pub fn row_before(&self, y: usize) -> f32 {
        if y < self.rows.len() {
            return y as f32 - self.rows.len() as f32;
        }
        let left = (0..H).filter(|q| !self.rows.contains(q)).nth(y - self.rows.len());
        left.unwrap_or(y) as f32
    }
}

/// A crate on its way overboard.
pub struct Flung {
    pub cells: Cells,
    pub good: Good,
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    pub a: f32,
    va: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Speck {
    Dust,
    Gold,
    Water,
}

pub struct Bit {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    pub t: f32,
    pub r: f32,
    pub kind: Speck,
}

pub struct Play {
    pub game: Game,
    /// No ship is being loaded: the picture behind the first menu.
    pub idle: bool,
    /// The middle of the hanging crate, and how it's turned, as seen.
    pub x: f32,
    pub y: f32,
    pub a: f32,
    pub needle: f32,
    /// The dashed marker: the lean if the crate were let go.
    pub marker: f32,
    pub sea_t: f32,
    pub sway: f32,
    sway_v: f32,
    pub clock: f32,
    drop: f32,
    sit: f32,
    /// Storm: seconds spent in the red.
    pub danger: f32,
    pub fall: Option<Fall>,
    pub stow: Option<Stow>,
    pub bits: Vec<Bit>,
    pub flung: Option<Flung>,
    pub sinking: f32,
    warned: f32,
    /// Seconds since the game ended.
    pub over_for: f32,
    /// Seconds of loading.
    pub seconds: f32,
    held: Vec<(Act, f32)>,
    later: Vec<(f32, Sfx)>,
    pub events: VecDeque<Event>,
    random: u32,
}

/// The middle of some squares.
pub fn middle(cells: &[(i32, i32)]) -> (f32, f32) {
    let (w, h) = extent(cells);
    (w as f32 / 2.0, h as f32 / 2.0)
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

impl Play {
    pub fn new(game: Game) -> Play {
        let mut p = Play {
            game,
            idle: false,
            x: 0.0,
            y: 0.0,
            a: 0.0,
            needle: 0.0,
            marker: 0.0,
            sea_t: 0.0,
            sway: 0.0,
            sway_v: 0.0,
            clock: 0.0,
            drop: 0.0,
            sit: 0.0,
            danger: 0.0,
            fall: None,
            stow: None,
            bits: Vec::new(),
            flung: None,
            sinking: 0.0,
            warned: -10.0,
            over_for: 0.0,
            seconds: 0.0,
            held: Vec::new(),
            later: Vec::new(),
            events: VecDeque::new(),
            random: 0x9E37_79B9,
        };
        p.hang();
        p.marker = p.game.lean_with();
        p
    }

    /// An empty ship at rest.
    pub fn idle() -> Play {
        Play { idle: true, ..Play::new(Game::new(Mode::Calm, 1)) }
    }

    /// The next crate swings in from the crane.
    fn hang(&mut self) {
        self.x = self.target().0;
        self.y = -4.5;
        self.a = 0.0;
        self.drop = 0.0;
        self.sit = 0.0;
        self.fall = None;
    }

    /// Where the middle of the hanging crate belongs.
    fn target(&self) -> (f32, f32) {
        let (w, h) = middle(&self.game.now.cells);
        (self.game.now.x as f32 + w, self.game.now.y as f32 + h)
    }

    fn random(&mut self) -> f32 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        (self.random >> 8) as f32 / (1u32 << 24) as f32
    }

    fn sound(&mut self, s: Sfx) {
        self.events.push_back(Event::Sound(s));
    }

    fn say(&mut self, text: impl Into<String>) {
        self.events.push_back(Event::Say(text.into()));
    }

    /// Something is happening by itself, so the crate can't be moved.
    pub fn busy(&self) -> bool {
        self.idle || self.game.over.is_some() || self.stow.is_some() || self.fall.is_some()
    }

    /// The lean she has now, swell included.
    pub fn lean_now(&self) -> f32 {
        self.game.lean() + self.game.swell(self.clock)
    }

    // ----- The player's hands ------------------------------------------------------

    pub fn press(&mut self, act: Act, repeat: Repeat) {
        if act.repeats() && !self.held.iter().any(|(a, _)| *a == act) {
            self.held.push((act, if act == Act::Down { 0.05 } else { repeat.first() }));
        }
        self.act(act);
    }

    pub fn release(&mut self, act: Act) {
        self.held.retain(|(a, _)| *a != act);
    }

    pub fn let_go_of_everything(&mut self) {
        self.held.clear();
    }

    /// Moving a resting crate gives a little more time.
    fn moved(&mut self) {
        self.sit = (self.sit - 0.25).max(0.0);
    }

    pub fn act(&mut self, act: Act) {
        if self.busy() {
            return;
        }
        match act {
            Act::Left | Act::Right => {
                if self.game.shift(if act == Act::Left { -1 } else { 1 }) {
                    self.sound(Sfx::Tick);
                    self.moved();
                }
            }
            Act::Turn | Act::TurnBack => {
                let d = if act == Act::Turn { 1 } else { -1 };
                if self.game.spin(d) {
                    self.a -= d as f32 * PI / 2.0;
                    self.sound(Sfx::Turn);
                    self.moved();
                }
            }
            Act::Down => {
                if self.game.lower() {
                    self.drop = 0.0;
                    self.game.score += 1;
                } else {
                    self.settle();
                }
            }
            Act::Drop => {
                let y = self.game.rest();
                let to = y as f32 + middle(&self.game.now.cells).1;
                self.game.score += (y - self.game.now.y) as u32;
                self.game.now.y = y;
                self.fall = Some(Fall { from: self.y, to, t: 0.0, len: 0.05 + 0.018 * (to - self.y).max(0.0) });
            }
            Act::Throw => {
                if self.game.overboard == 0 {
                    return self.say("No throws left. Stow more rows to earn one.");
                }
                // Over the higher side, so it's clear of the crates.
                let side = if self.game.lean() > 0.0 { -1.0 } else { 1.0 };
                self.flung = Some(Flung {
                    cells: self.game.now.cells.clone(),
                    good: self.game.now.good,
                    x: self.x,
                    y: self.y.min(-1.5),
                    vx: side * 9.0,
                    vy: -9.0,
                    a: self.a,
                    va: side * 4.0,
                });
                self.game.throw_over();
                self.hang();
                self.sound(Sfx::Turn);
                self.say("Overboard it goes.");
                self.events.push_back(Event::Landed);
            }
        }
    }

    // ----- Landing -----------------------------------------------------------------

    fn settle(&mut self) {
        let now = self.game.now.clone();
        let (x, y) = self.target();
        (self.x, self.y, self.a) = (x, y, 0.0);
        self.sit = 0.0;
        let out = self.game.land();
        self.sound(Sfx::Thud(now.good.index() as u8));
        self.events.push_back(Event::Rumble(0.12 + 0.1 * now.good.weight() as f32, 70));
        for &(a, b) in &now.cells {
            // Dust, under the lowest square of each column.
            if !now.cells.contains(&(a, b + 1)) {
                let vx = (self.random() - 0.5) * 2.0;
                let (x, y) = ((now.x + a) as f32 + 0.5, (now.y + b) as f32 + 1.0);
                self.bits.push(Bit { x, y, vx, vy: -1.5, t: 0.4, r: 0.12, kind: Speck::Dust });
            }
        }
        if out.rows.is_empty() {
            self.after();
        } else {
            self.stowing(out);
        }
    }

    fn stowing(&mut self, out: Landing) {
        let n = out.rows.len();
        self.say(format!(
            "{}{} stowed: {} points.{}",
            if out.even { "Even keel, points doubled! " } else { "" },
            if n > 1 { format!("{n} rows") } else { "A row".to_string() },
            out.points,
            if out.port { " New port reached, one more throw." } else { "" }
        ));
        if out.even {
            self.sound(Sfx::Even);
        }
        if out.port {
            self.later.push((0.7, Sfx::Bell));
        }
        self.stow = Some(Stow { rows: out.rows, before: out.before, t: 0.0, done: 0 });
    }

    /// The crate has landed and any rows are stowed.
    fn after(&mut self) {
        if self.game.over.is_some() {
            return self.finish();
        }
        self.hang();
        if let Some(n) = self.game.crates_to_right_her() {
            self.sound(Sfx::Warn);
            self.events.push_back(Event::Rumble(0.6, 250));
            let left = if n == 1 { "This crate must".to_string() } else { format!("{n} crates to") };
            self.say(format!("She is listing! {left} put her right."));
        }
        self.events.push_back(Event::Landed);
    }

    fn finish(&mut self) {
        self.over_for = 0.0;
        if self.game.over == Some(Over::Capsized) {
            self.sound(Sfx::Over);
            self.events.push_back(Event::Rumble(0.9, 700));
            self.say("She has capsized.");
        } else {
            self.sound(Sfx::Warn);
            self.say("The hold is full.");
        }
        self.events.push_back(Event::Over);
    }

    // ----- Time ----------------------------------------------------------------------

    pub fn advance(&mut self, dt: f32, motion: bool, repeat: Repeat) {
        let mut left = dt.min(0.05);
        while left > 0.0 {
            self.step(left.min(STEP), motion, repeat);
            left -= STEP;
        }
    }

    fn step(&mut self, dt: f32, motion: bool, repeat: Repeat) {
        let storm = self.game.mode == Mode::Storm;
        if motion {
            self.sea_t += dt * if storm { 0.6 } else { 0.45 };
        }
        if self.idle {
            return;
        }
        self.clock += dt;
        for i in 0..self.later.len() {
            self.later[i].0 -= dt;
            if self.later[i].0 <= 0.0 {
                self.sound(self.later[i].1);
            }
        }
        self.later.retain(|(t, _)| *t > 0.0);
        self.repeat_held(dt, repeat);

        let mut want = self.lean_now().clamp(-MOST_LEAN, MOST_LEAN);
        if self.stow.is_some() {
            self.seconds += dt;
            self.step_stow(dt);
        } else if self.fall.is_some() {
            self.seconds += dt;
            self.step_fall(dt);
        } else if self.game.over.is_none() {
            self.seconds += dt;
            self.step_crane(dt);
            if storm && self.game.over.is_none() {
                self.step_danger(dt);
            }
        }
        if self.game.over.is_some() {
            self.over_for += dt;
        }
        let capsized = self.game.over == Some(Over::Capsized);
        if capsized {
            self.sinking += dt;
            let side = if self.lean_now() > 0.0 { 1.0 } else { -1.0 };
            want = side * mix(MOST_LEAN, 23.0, ease((self.sinking / 3.4).min(1.0)));
        }
        // The ship follows slowly and without bounce; the needle follows by itself.
        let stiff: f32 = if capsized { 14.0 } else { 5.0 };
        self.sway_v += ((want - self.sway) * stiff - self.sway_v * 2.0 * stiff.sqrt()) * dt;
        self.sway += self.sway_v * dt;
        self.needle += (want - self.needle) * (1.0 - (-dt * 6.0).exp());
        if !self.busy() {
            let will = self.game.lean_with() + self.game.swell(self.clock);
            self.marker += (will - self.marker) * (1.0 - (-dt * 22.0).exp());
        }
        self.step_flung(dt);
        for b in &mut self.bits {
            b.t -= dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.vy += 9.0 * dt;
        }
        self.bits.retain(|b| b.t > 0.0);
    }

    fn repeat_held(&mut self, dt: f32, repeat: Repeat) {
        for i in 0..self.held.len() {
            self.held[i].1 -= dt;
            while self.held[i].1 <= 0.0 {
                self.held[i].1 += if self.held[i].0 == Act::Down { 0.045 } else { repeat.next() };
                self.act(self.held[i].0);
            }
        }
    }

    /// Stowing the full rows, one square after another.
    fn step_stow(&mut self, dt: f32) {
        let Some(s) = &mut self.stow else { return };
        s.t += dt;
        let mut going = Vec::new();
        while s.done < s.squares() && s.t > 0.12 + s.done as f32 * s.gap() {
            going.push((s.done % W, s.rows[s.done / W]));
            s.done += 1;
        }
        let finished = s.t > s.end() + 0.4;
        for (x, y) in going {
            self.sound(Sfx::Stow(x as u8));
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            self.bits.push(Bit { x, y, vx: 0.0, vy: -2.5, t: 0.35, r: 0.16, kind: Speck::Gold });
        }
        if finished {
            self.stow = None;
            self.after();
        }
    }

    /// The crate dropping into the hold.
    fn step_fall(&mut self, dt: f32) {
        let x = self.target().0;
        let Some(f) = &mut self.fall else { return };
        f.t += dt;
        let p = (f.t / f.len).min(1.0);
        self.y = mix(f.from, f.to, p * p);
        self.x = mix(self.x, x, 1.0 - (-dt * 40.0).exp());
        self.a *= (-dt * 40.0).exp();
        if p >= 1.0 {
            self.fall = None;
            self.settle();
        }
    }

    /// The crane lowering the crate, a row at a time.
    fn step_crane(&mut self, dt: f32) {
        let pace = self.game.pace();
        self.drop += dt;
        if self.game.can_lower() {
            self.sit = 0.0;
            if self.drop >= pace {
                self.drop = 0.0;
                self.game.lower();
            }
        } else {
            self.sit += dt;
            self.drop = 0.0;
            if self.sit > SIT {
                return self.settle();
            }
        }
        let (x, y) = self.target();
        let part = if self.game.can_lower() { (self.drop / pace).min(1.0) } else { 0.0 };
        self.x = mix(self.x, x, 1.0 - (-dt * 24.0).exp());
        self.y = mix(self.y, y + part, 1.0 - (-dt * 16.0).exp());
        self.a *= (-dt * 18.0).exp();
    }

    /// Storm: she can stand the red for only so long.
    fn step_danger(&mut self, dt: f32) {
        if self.stow.is_some() || self.fall.is_some() {
            return;
        }
        if self.lean_now().abs() <= 1.0 {
            self.danger = (self.danger - dt * 0.7).max(0.0);
            return;
        }
        self.danger += dt;
        if self.clock - self.warned > 0.8 {
            self.warned = self.clock;
            self.sound(Sfx::Warn);
            self.events.push_back(Event::Rumble(0.5, 200));
        }
        if self.danger > STAND {
            self.game.over = Some(Over::Capsized);
            self.finish();
        }
    }

    fn step_flung(&mut self, dt: f32) {
        let Some(f) = &mut self.flung else { return };
        f.vy += 26.0 * dt;
        f.x += f.vx * dt;
        f.y += f.vy * dt;
        f.a += f.va * dt;
        if f.y > 10.0 {
            let x = f.x;
            self.flung = None;
            self.sound(Sfx::Splash);
            for _ in 0..16 {
                let (x, vx) = (x + (self.random() - 0.5) * 2.0, (self.random() - 0.5) * 7.0);
                let vy = -4.0 - self.random() * 6.0;
                self.bits.push(Bit { x, y: 9.5, vx, vy, t: 0.8, r: 0.18, kind: Speck::Water });
            }
        }
    }

    // ----- In words --------------------------------------------------------------------

    pub fn tilt_text(&self) -> String {
        let l = self.lean_now();
        let side = if l > 0.0 { "right" } else { "left" };
        match l.abs() {
            a if a <= 0.2 => "On an even keel".to_string(),
            a if a <= 0.65 => format!("Leaning {side}"),
            a if a <= 1.0 => format!("Leaning hard {side}"),
            _ => format!("In the red, {side}"),
        }
    }

    pub fn warning_text(&self) -> String {
        if self.idle || self.game.over.is_some() {
            return String::new();
        }
        if self.danger > 0.05 {
            return format!("{:.1} s to right her", (STAND - self.danger).max(0.0));
        }
        match self.game.crates_to_right_her() {
            Some(1) => "Last crate to right her".to_string(),
            Some(n) => format!("{n} crates to right her"),
            None => String::new(),
        }
    }

    pub fn queue(&self) -> &[Waiting] {
        if self.idle {
            &[]
        } else {
            &self.game.queue
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(p: &mut Play, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            p.advance(1.0 / 60.0, true, Repeat::Normal);
        }
    }

    #[test]
    fn a_crate_comes_down_and_lands_by_itself() {
        let mut p = Play::new(Game::new(Mode::Calm, 4));
        run(&mut p, 5.0);
        assert_eq!(p.game.crates, 0);
        run(&mut p, 11.0);
        assert_eq!(p.game.crates, 1);
        assert!(p.events.contains(&Event::Landed));
    }

    #[test]
    fn letting_go_lands_it_soon_and_scores_the_way_down() {
        let mut p = Play::new(Game::new(Mode::Calm, 4));
        let rows = p.game.rest() - p.game.now.y;
        let squares = p.game.now.cells.len();
        p.press(Act::Drop, Repeat::Normal);
        assert!(p.busy());
        run(&mut p, 0.6);
        assert_eq!((p.game.crates, p.game.score), (1, rows as u32 + squares as u32));
    }

    #[test]
    fn holding_left_reaches_the_side_and_stops_when_released() {
        let mut p = Play::new(Game::new(Mode::Calm, 4));
        p.press(Act::Left, Repeat::Normal);
        run(&mut p, 0.8);
        assert_eq!(p.game.now.x, 0);
        p.release(Act::Left);
        p.press(Act::Right, Repeat::Normal);
        p.release(Act::Right);
        run(&mut p, 0.5);
        assert_eq!(p.game.now.x, 1);
    }

    /// Weight on one side only, a storm, and no attempt to right her.
    #[test]
    fn a_storm_capsizes_a_ship_left_in_the_red() {
        let mut p = Play::new(Game::new(Mode::Storm, 4));
        for y in 2..H {
            p.game.hold[y][11] = Some(mobe_keel::engine::Cargo { good: Good::Iron, id: 1 });
        }
        run(&mut p, 2.0);
        assert!(p.danger > 1.5 && p.game.over.is_none());
        assert!(p.warning_text().ends_with("to right her"));
        run(&mut p, 1.5);
        assert_eq!(p.game.over, Some(Over::Capsized));
        assert_eq!(p.events.iter().filter(|e| **e == Event::Over).count(), 1);
        run(&mut p, 6.0);
        assert!(p.sway > 20.0, "she should have rolled over: {}", p.sway);
    }

    #[test]
    fn the_ship_does_not_bounce() {
        let mut p = Play::new(Game::new(Mode::Calm, 4));
        for y in 6..H {
            p.game.hold[y][11] = Some(mobe_keel::engine::Cargo { good: Good::Timber, id: 1 });
        }
        let lean = p.game.lean();
        for _ in 0..300 {
            p.advance(1.0 / 60.0, true, Repeat::Normal);
            assert!(p.sway <= lean + 0.02, "{} went past {lean}", p.sway);
        }
        assert!((p.sway - lean).abs() < 0.03);
    }

    #[test]
    fn rows_are_stowed_one_square_at_a_time() {
        let mut p = Play::new(Game::new(Mode::Calm, 4));
        for x in 0..W {
            p.game.hold[H - 1][x] = Some(mobe_keel::engine::Cargo { good: Good::Tea, id: 1 });
        }
        // Take out just the squares the hanging crate will fill.
        let shape = mobe_keel::engine::Shape::Bar;
        p.game.now = mobe_keel::engine::Hanging { shape, good: Good::Tea, cells: shape.cells(), x: 4, y: -1 };
        for x in 4..7 {
            p.game.hold[H - 1][x] = None;
        }
        p.act(Act::Drop);
        run(&mut p, 0.55);
        assert!(p.stow.is_some());
        run(&mut p, 2.0);
        assert!(p.stow.is_none());
        assert_eq!(p.game.rows, 1);
        let stowed = p.events.iter().filter(|e| matches!(e, Event::Sound(Sfx::Stow(_)))).count();
        assert_eq!(stowed, W);
    }

    #[test]
    fn a_thrown_crate_makes_a_splash() {
        let mut p = Play::new(Game::new(Mode::Calm, 4));
        p.act(Act::Throw);
        assert_eq!(p.game.overboard, 2);
        run(&mut p, 3.0);
        assert!(p.flung.is_none());
        assert!(p.events.contains(&Event::Sound(Sfx::Splash)));
    }
}
