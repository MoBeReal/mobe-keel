//! The rules of Keel. No drawing here, so tests and simulated players can use them too.
//!
//! The web prototype's engine.js is the authority: tests/prototype.rs replays games that
//! were played with it, in a hold as low as the prototype's, and checks that every number
//! comes out the same. Only the way a crate turns is different (tests/prototype.rs has the
//! prototype's own).

/// The hold is 12 wide and 20 high.
pub const W: usize = 12;
pub const H: usize = 20;
/// How high it was in the prototype and up to version 0.2.0.
pub const OLD_H: usize = 12;
/// Rows above the hold where crates can hang (and turn).
const ABOVE: i32 = 5;
/// How much turning force tips an empty ship to her limit.
const STEADY: i32 = 100;
/// Calm: crates you get to put a bad list right.
pub const LIST_CRATES: u32 = 2;
/// Calm: beyond this lean she goes over at once.
const TOO_FAR: f32 = 1.7;
/// Storm: how many seconds she can stand being in the red.
pub const STAND: f32 = 3.0;
/// With the lean at most this when a row is stowed, the row counts double.
pub const EVEN: f32 = 0.2;
/// Rows to stow before the next port.
pub const ROWS_A_PORT: u32 = 6;
pub const MOST_THROWS: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Bar,
    Corner,
    Boot,
    BootMirror,
    Cradle,
    Long,
    LongMirror,
    // The classic ones, of four squares each.
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl Shape {
    pub const ALL: [Shape; 14] = [
        Shape::Bar,
        Shape::Corner,
        Shape::Boot,
        Shape::BootMirror,
        Shape::Cradle,
        Shape::Long,
        Shape::LongMirror,
        Shape::I,
        Shape::O,
        Shape::T,
        Shape::S,
        Shape::Z,
        Shape::J,
        Shape::L,
    ];

    fn rows(self) -> &'static [&'static str] {
        match self {
            Shape::Bar => &["###"],
            Shape::Corner => &["##", "#."],
            Shape::Boot => &["##", "##", "#."],
            Shape::BootMirror => &["##", "##", ".#"],
            Shape::Cradle => &["#.#", "###"],
            Shape::Long => &["####", "#..."],
            Shape::LongMirror => &["####", "...#"],
            Shape::I => &["####"],
            Shape::O => &["##", "##"],
            Shape::T => &[".#.", "###"],
            Shape::S => &[".##", "##."],
            Shape::Z => &["##.", ".##"],
            Shape::J => &["#..", "###"],
            Shape::L => &["..#", "###"],
        }
    }

    /// The squares it fills, from its top left corner.
    pub fn cells(self) -> Cells {
        let mut out = Vec::new();
        for (y, row) in self.rows().iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c == '#' {
                    out.push((x as i32, y as i32));
                }
            }
        }
        out
    }

    /// A shape turns within a square as wide as its longer side, about the middle of it, so
    /// that four turns bring it back to the same place. This is where the top left corner of
    /// the shape itself is in that square after `n` turns clockwise.
    fn corner(self, n: i32) -> (i32, i32) {
        let cells = self.cells();
        let (w, h) = extent(&cells);
        let size = w.max(h);
        // Flat shapes lie in the middle, or just above it.
        let (mut left, mut top) = ((size - w) / 2, (size - h) / 2);
        let (mut w, mut h) = (w, h);
        for _ in 0..n.rem_euclid(4) {
            (left, top) = (size - top - h, left);
            (w, h) = (h, w);
        }
        (left, top)
    }

    /// The name used in saved games.
    fn key(self) -> &'static str {
        match self {
            Shape::Bar => "bar3",
            Shape::Corner => "corner",
            Shape::Boot => "boot",
            Shape::BootMirror => "boot2",
            Shape::Cradle => "cradle",
            Shape::Long => "long",
            Shape::LongMirror => "long2",
            Shape::I => "i",
            Shape::O => "o",
            Shape::T => "t",
            Shape::S => "s",
            Shape::Z => "z",
            Shape::J => "j",
            Shape::L => "l",
        }
    }

    fn from_key(key: &str) -> Option<Shape> {
        Shape::ALL.into_iter().find(|s| s.key() == key)
    }
}

/// Which shapes the crates have. A ship keeps the ones she was started with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Crates {
    /// The game's own.
    #[default]
    Keel,
    /// The seven that many players know from other games.
    Classic,
}

impl Crates {
    pub const ALL: [Crates; 2] = [Crates::Keel, Crates::Classic];

    pub fn name(self) -> &'static str {
        match self {
            Crates::Keel => "Keel",
            Crates::Classic => "Classic",
        }
    }

    /// The name used in files.
    pub fn key(self) -> &'static str {
        match self {
            Crates::Keel => "keel",
            Crates::Classic => "classic",
        }
    }

    pub fn from_key(key: &str) -> Option<Crates> {
        Crates::ALL.into_iter().find(|c| c.key() == key)
    }

    /// Each shape once.
    pub fn shapes(self) -> &'static [Shape] {
        const ALL: &[Shape] = &Shape::ALL;
        let (keel, classic) = ALL.split_at(7);
        match self {
            Crates::Keel => keel,
            Crates::Classic => classic,
        }
    }

    /// One bag: every shape comes round. Of Keel's own, the small ones come twice.
    fn bag(self) -> &'static [Shape] {
        match self {
            Crates::Keel => &[
                Shape::Bar,
                Shape::Bar,
                Shape::Corner,
                Shape::Corner,
                Shape::Boot,
                Shape::BootMirror,
                Shape::Cradle,
                Shape::Long,
                Shape::LongMirror,
            ],
            Crates::Classic => &[Shape::I, Shape::O, Shape::T, Shape::S, Shape::Z, Shape::J, Shape::L],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Good {
    Tea,
    Timber,
    Iron,
}

impl Good {
    pub const ALL: [Good; 3] = [Good::Tea, Good::Timber, Good::Iron];

    /// What one square of it weighs.
    pub fn weight(self) -> i32 {
        match self {
            Good::Tea => 1,
            Good::Timber => 2,
            Good::Iron => 4,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Good::Tea => "Tea",
            Good::Timber => "Timber",
            Good::Iron => "Iron",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Calm,
    Storm,
}

impl Mode {
    pub const ALL: [Mode; 2] = [Mode::Calm, Mode::Storm];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Calm => "Calm harbour",
            Mode::Storm => "Storm sea",
        }
    }

    /// The name used in files.
    pub fn key(self) -> &'static str {
        match self {
            Mode::Calm => "calm",
            Mode::Storm => "storm",
        }
    }

    pub fn from_key(key: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.key() == key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    Capsized,
    Full,
}

/// Squares, as (across, down).
pub type Cells = Vec<(i32, i32)>;

/// A square of cargo in the hold. `id` tells which crate it came with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cargo {
    pub good: Good,
    pub id: u32,
}

pub type Hold = Vec<[Option<Cargo>; W]>;

/// A crate waiting on the quay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub shape: Shape,
    pub good: Good,
}

/// The crate on the crane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hanging {
    pub shape: Shape,
    pub good: Good,
    pub cells: Cells,
    pub x: i32,
    pub y: i32,
}

impl Hanging {
    /// How many quarter turns clockwise it is from how it came.
    fn facing(&self) -> i32 {
        let plain = self.shape.cells();
        (0..4).find(|&n| turned(&plain, n) == self.cells).unwrap_or(0)
    }
}

/// What happened when a crate was let go.
#[derive(Clone, Debug, Default)]
pub struct Landing {
    /// The full rows, from the top, as they were before they were stowed.
    pub rows: Vec<usize>,
    /// The hold just before they were stowed.
    pub before: Hold,
    pub points: u32,
    pub even: bool,
    pub port: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub mode: Mode,
    pub shapes: Crates,
    seed: i32,
    pub hold: Hold,
    pub queue: Vec<Waiting>,
    bag: Vec<Shape>,
    pub now: Hanging,
    pub score: u32,
    pub rows: u32,
    pub crates: u32,
    /// Throws overboard left.
    pub overboard: u32,
    /// Calm: how many crates in a row have left her in the red.
    pub listing: u32,
    pub over: Option<Over>,
    id: u32,
    /// How many times rows were stowed on an even keel.
    pub even: u32,
}

/// Width and height of some squares.
pub fn extent(cells: &[(i32, i32)]) -> (i32, i32) {
    cells.iter().fold((0, 0), |(w, h), &(x, y)| (w.max(x + 1), h.max(y + 1)))
}

/// Squares turned clockwise `n` quarter turns (or back, if negative).
pub fn turned(cells: &[(i32, i32)], n: i32) -> Cells {
    let mut c = cells.to_vec();
    for _ in 0..n.rem_euclid(4) {
        let h = extent(&c).1 - 1;
        for p in &mut c {
            *p = (h - p.1, p.0);
        }
    }
    c
}

/// Distance from the keel line, in half squares (so that it is a whole number).
fn arm(x: usize) -> i32 {
    2 * x as i32 - (W as i32 - 1)
}

fn force(hold: &[[Option<Cargo>; W]]) -> f32 {
    let mut sum = 0;
    for row in hold {
        for (x, c) in row.iter().enumerate() {
            if let Some(c) = c {
                sum += c.good.weight() * arm(x);
            }
        }
    }
    sum as f32 / 2.0
}

/// Stowed cargo steadies the ship.
pub fn steadiness(rows: u32) -> f32 {
    (STEADY + 2 * rows.min(40) as i32) as f32
}

fn is_full(row: &[Option<Cargo>; W]) -> bool {
    row.iter().all(|c| c.is_some())
}

impl Game {
    pub fn new(mode: Mode, shapes: Crates, seed: i32) -> Game {
        Game::with_height(H, mode, shapes, seed)
    }

    /// A ship with a hold of another height, for comparing with the prototype.
    pub fn with_height(height: usize, mode: Mode, shapes: Crates, seed: i32) -> Game {
        let blank = Hanging { shape: Shape::Bar, good: Good::Tea, cells: Vec::new(), x: 0, y: 0 };
        let mut g = Game {
            mode,
            shapes,
            seed,
            hold: vec![[None; W]; height],
            queue: Vec::new(),
            bag: Vec::new(),
            now: blank,
            score: 0,
            rows: 0,
            crates: 0,
            overboard: 3,
            listing: 0,
            over: None,
            id: 0,
            even: 0,
        };
        while g.queue.len() < 3 {
            let w = g.draw();
            g.queue.push(w);
        }
        g.next();
        g
    }

    /// The next random number, from 0 up to 1 (the generator is Mulberry32).
    fn roll(&mut self) -> f64 {
        self.seed = self.seed.wrapping_add(0x6D2B_79F5);
        let a = self.seed as u32;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4_294_967_296.0
    }

    /// Which port she is at, counting from 1.
    pub fn port(&self) -> u32 {
        1 + self.rows / ROWS_A_PORT
    }

    fn draw(&mut self) -> Waiting {
        if self.bag.is_empty() {
            self.bag = self.shapes.bag().to_vec();
            for i in (1..self.bag.len()).rev() {
                let j = (self.roll() * (i + 1) as f64) as usize;
                self.bag.swap(i, j);
            }
        }
        let iron = (0.12 + 0.03 * (self.port() - 1) as f64).min(0.3);
        let tea = 0.38;
        let r = self.roll();
        let shape = self.bag.pop().expect("the bag was just filled");
        let good = if r < iron {
            Good::Iron
        } else if r < iron + tea {
            Good::Tea
        } else {
            Good::Timber
        };
        Waiting { shape, good }
    }

    /// Hang the next crate from the crane.
    fn next(&mut self) {
        let n = self.queue.remove(0);
        let w = self.draw();
        self.queue.push(w);
        let cells = n.shape.cells();
        let (w, h) = extent(&cells);
        self.now = Hanging { shape: n.shape, good: n.good, cells, x: (W as i32 - w) / 2, y: -h };
    }

    /// Is there room for these squares here?
    pub fn free(&self, cells: &[(i32, i32)], x: i32, y: i32) -> bool {
        cells.iter().all(|&(a, b)| {
            let (x, y) = (x + a, y + b);
            (0..W as i32).contains(&x)
                && y < self.hold.len() as i32
                && if y < 0 { y >= -ABOVE } else { self.hold[y as usize][x as usize].is_none() }
        })
    }

    fn fits(&self, x: i32, y: i32) -> bool {
        self.free(&self.now.cells, x, y)
    }

    /// Move the crate one square across.
    pub fn shift(&mut self, d: i32) -> bool {
        let ok = self.fits(self.now.x + d, self.now.y);
        if ok {
            self.now.x += d;
        }
        ok
    }

    /// Turn the crate clockwise (1) or back (-1), nudging it if something is in the way.
    pub fn spin(&mut self, d: i32) -> bool {
        let cells = turned(&self.now.cells, d);
        let facing = self.now.facing();
        let (from, to) = (self.now.shape.corner(facing), self.now.shape.corner(facing + d));
        let (x, y) = (self.now.x + to.0 - from.0, self.now.y + to.1 - from.1);
        // Aside or up a row, and up two only if nothing else will do: a long crate on the floor.
        let aside = [0, -d, d, -2 * d, 2 * d];
        let near = aside.into_iter().flat_map(|k| [(k, 0), (k, -1)]);
        let high = aside.into_iter().map(|k| (k, -2));
        let Some((k, up)) = near.chain(high).find(|&(k, up)| self.free(&cells, x + k, y + up)) else { return false };
        (self.now.x, self.now.y) = (x + k, y + up);
        self.now.cells = cells;
        true
    }

    /// Can the crate come down another row?
    pub fn can_lower(&self) -> bool {
        self.fits(self.now.x, self.now.y + 1)
    }

    pub fn lower(&mut self) -> bool {
        let ok = self.can_lower();
        if ok {
            self.now.y += 1;
        }
        ok
    }

    /// The row where the crate would come to rest if it were let go now.
    pub fn rest(&self) -> i32 {
        let mut y = self.now.y;
        while self.fits(self.now.x, y + 1) {
            y += 1;
        }
        y
    }

    /// How far she leans: -1 to 1 is safe. Negative is to the left.
    pub fn lean(&self) -> f32 {
        force(&self.hold) / steadiness(self.rows)
    }

    /// The lean if the crate were let go where it is.
    pub fn lean_with(&self) -> f32 {
        let y = self.rest();
        let mut hold = self.hold.clone();
        for &(a, b) in &self.now.cells {
            if y + b >= 0 {
                hold[(y + b) as usize][(self.now.x + a) as usize] = Some(Cargo { good: self.now.good, id: 0 });
            }
        }
        hold.retain(|r| !is_full(r));
        force(&hold) / steadiness(self.rows + (self.hold.len() - hold.len()) as u32)
    }

    /// Let the crate go where it is.
    pub fn land(&mut self) -> Landing {
        self.id += 1;
        self.crates += 1;
        let mut out = Landing::default();
        let mut sticks_out = false;
        for &(a, b) in &self.now.cells {
            let y = self.now.y + b;
            if y < 0 {
                sticks_out = true;
            } else {
                self.hold[y as usize][(self.now.x + a) as usize] = Some(Cargo { good: self.now.good, id: self.id });
            }
        }
        if sticks_out {
            self.over = Some(Over::Full);
            return out;
        }
        let height = self.hold.len();
        out.rows = (0..height).filter(|&y| is_full(&self.hold[y])).collect();
        if !out.rows.is_empty() {
            out.before = self.hold.clone();
            let n = out.rows.len() as u32;
            self.hold.retain(|r| !is_full(r));
            while self.hold.len() < height {
                self.hold.insert(0, [None; W]);
            }
            let port = self.port();
            self.rows += n;
            out.even = self.lean().abs() <= EVEN;
            self.even += out.even as u32;
            out.points = 100 * n * n * if out.even { 2 } else { 1 };
            if self.port() > port {
                out.port = true;
                self.overboard = MOST_THROWS.min(self.overboard + 1);
            }
        }
        self.score += out.points + self.now.cells.len() as u32;
        if self.mode == Mode::Calm {
            let lean = self.lean().abs();
            if lean > TOO_FAR {
                self.over = Some(Over::Capsized);
            } else if lean > 1.0 {
                self.listing += 1;
                if self.listing > LIST_CRATES {
                    self.over = Some(Over::Capsized);
                }
            } else {
                self.listing = 0;
            }
        }
        if self.over.is_none() {
            self.next();
        }
        out
    }

    /// Calm: crates left to put her right, when she is in the red.
    pub fn crates_to_right_her(&self) -> Option<u32> {
        (self.mode == Mode::Calm && self.listing > 0 && self.over.is_none()).then(|| LIST_CRATES + 1 - self.listing)
    }

    /// Throw the crate on the crane overboard, if there are throws left.
    pub fn throw_over(&mut self) -> bool {
        if self.overboard == 0 || self.over.is_some() {
            return false;
        }
        self.overboard -= 1;
        self.next();
        true
    }

    /// Storm: what the swell adds to the lean, `t` seconds in.
    pub fn swell(&self, t: f32) -> f32 {
        if self.mode == Mode::Calm {
            return 0.0;
        }
        let size = (0.25 + 0.05 * (self.port() - 1) as f32).min(0.55);
        size * ((t * 0.5).sin() + 0.4 * (t * 0.93).sin()) / 1.4
    }

    /// Seconds the crane takes to lower a crate by one row.
    pub fn pace(&self) -> f32 {
        match self.mode {
            Mode::Calm => 0.9,
            Mode::Storm => (0.62 * 0.88f32.powi(self.port() as i32 - 1)).max(0.17),
        }
    }

    // ----- Saving ---------------------------------------------------------------

    /// The game as text, to carry on later.
    pub fn to_text(&self) -> String {
        let waiting = |w: &Waiting| format!("{}:{}", w.shape.key(), w.good.index());
        let list = |v: Vec<String>| v.join(" ");
        let mut out = String::from("# MoBe Keel: a ship being loaded\n");
        let numbers = [
            ("seed", self.seed as i64),
            ("score", self.score as i64),
            ("rows", self.rows as i64),
            ("crates", self.crates as i64),
            ("overboard", self.overboard as i64),
            ("listing", self.listing as i64),
            ("id", self.id as i64),
            ("even", self.even as i64),
            ("x", self.now.x as i64),
            ("y", self.now.y as i64),
        ];
        out += &format!("mode={}\n", self.mode.key());
        out += &format!("shapes={}\n", self.shapes.key());
        for (k, v) in numbers {
            out += &format!("{k}={v}\n");
        }
        out += &format!("now={}\n", waiting(&Waiting { shape: self.now.shape, good: self.now.good }));
        out += &format!("cells={}\n", list(self.now.cells.iter().map(|(x, y)| format!("{x},{y}")).collect()));
        out += &format!("queue={}\n", list(self.queue.iter().map(waiting).collect()));
        out += &format!("bag={}\n", list(self.bag.iter().map(|s| s.key().to_string()).collect()));
        for row in &self.hold {
            let square = |c: &Option<Cargo>| c.map_or("-".to_string(), |c| format!("{}:{}", c.id, c.good.index()));
            out += &format!("row={}\n", list(row.iter().map(square).collect()));
        }
        out
    }

    /// Read a saved game. None if anything about it is wrong.
    pub fn from_text(text: &str) -> Option<Game> {
        let good = |s: &str| Good::ALL.get(s.parse::<usize>().ok()?).copied();
        let waiting = |s: &str| {
            let (shape, g) = s.split_once(':')?;
            Some(Waiting { shape: Shape::from_key(shape)?, good: good(g)? })
        };
        let value = |key: &str| {
            text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim()))
        };
        let count = |key: &str| value(key)?.parse::<u32>().ok().filter(|n| *n < 1_000_000_000);
        let place = |key: &str| value(key)?.parse::<i32>().ok().filter(|n| n.abs() < 100);
        let mut hold: Hold = Vec::new();
        for line in text.lines() {
            let Some(row) = line.strip_prefix("row=") else { continue };
            let squares: Vec<&str> = row.split_whitespace().collect();
            if squares.len() != W {
                return None;
            }
            let mut out = [None; W];
            for (to, s) in out.iter_mut().zip(squares) {
                if s != "-" {
                    let (id, g) = s.split_once(':')?;
                    *to = Some(Cargo { good: good(g)?, id: id.parse().ok()? });
                }
            }
            hold.push(out);
        }
        // Ships saved before the hold was made deeper keep their cargo, with more room above it.
        let mut y = place("y")?;
        if hold.len() == OLD_H {
            hold.splice(0..0, [[None; W]; H - OLD_H]);
            if y >= 0 {
                y += (H - OLD_H) as i32;
            }
        }
        let hanging = waiting(value("now")?)?;
        let mut cells = Vec::new();
        for s in value("cells")?.split_whitespace() {
            let (x, y) = s.split_once(',')?;
            cells.push((x.parse::<i32>().ok()?, y.parse::<i32>().ok()?));
        }
        // The squares must be the shape's own, turned some way round.
        let sorted = |mut c: Cells| {
            c.sort();
            c
        };
        let plain = hanging.shape.cells();
        if !(0..4).any(|n| sorted(turned(&plain, n)) == sorted(cells.clone())) {
            return None;
        }
        let g = Game {
            mode: Mode::from_key(value("mode")?)?,
            // Ships saved before there was a choice don't say.
            shapes: value("shapes").map_or(Some(Crates::Keel), Crates::from_key)?,
            seed: value("seed")?.parse().ok()?,
            hold,
            queue: value("queue")?.split_whitespace().map(waiting).collect::<Option<Vec<_>>>()?,
            bag: value("bag")?.split_whitespace().map(Shape::from_key).collect::<Option<Vec<_>>>()?,
            now: Hanging { shape: hanging.shape, good: hanging.good, cells, x: place("x")?, y },
            score: count("score")?,
            rows: count("rows")?,
            crates: count("crates")?,
            overboard: count("overboard")?.min(MOST_THROWS),
            listing: count("listing")?.min(LIST_CRATES),
            over: None,
            id: count("id")?,
            even: count("even")?,
        };
        let sound = g.hold.len() == H && g.queue.len() == 3 && !g.hold.iter().any(is_full) && g.fits(g.now.x, g.now.y);
        sound.then_some(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_turns_come_back() {
        for s in Shape::ALL {
            assert_eq!(turned(&s.cells(), 4), s.cells());
            let there = turned(&s.cells(), 1);
            assert_eq!(turned(&there, -1), s.cells());
            assert!((3..=5).contains(&s.cells().len()));
        }
    }

    /// The columns and rows a crate is on, in order.
    fn squares(g: &Game) -> Cells {
        let mut out: Cells = g.now.cells.iter().map(|c| (g.now.x + c.0, g.now.y + c.1)).collect();
        out.sort();
        out
    }

    fn hang(shape: Shape, x: i32, y: i32) -> Game {
        let mut g = Game::new(Mode::Calm, Crates::Keel, 1);
        g.now = Hanging { shape, good: Good::Tea, cells: shape.cells(), x, y };
        g
    }

    #[test]
    fn turning_does_not_move_a_crate_aside() {
        for shape in Shape::ALL {
            for d in [1, -1] {
                let mut g = hang(shape, 4, 8);
                let start = squares(&g);
                let middle = |g: &Game| 2 * g.now.x + extent(&g.now.cells).0;
                let mut sum = 0;
                for _ in 0..4 {
                    let before = middle(&g);
                    assert!(g.spin(d));
                    assert!((middle(&g) - before).abs() <= 1, "{shape:?} jumped");
                    sum += middle(&g) - before;
                }
                assert_eq!((sum, squares(&g)), (0, start.clone()), "{shape:?} drifted");
                // Turning back undoes a turn.
                for _ in 0..3 {
                    g.spin(d);
                    let there = squares(&g);
                    assert!(g.spin(d) && g.spin(-d));
                    assert_eq!(squares(&g), there, "{shape:?}");
                }
            }
        }
    }

    /// In an empty hold there is always room, by the sides and on the floor too, and turning
    /// a crate on the floor doesn't make it climb.
    #[test]
    fn crates_turn_by_the_sides_and_on_the_floor() {
        for shape in Shape::ALL {
            for d in [1, -1] {
                for turns in 0..4 {
                    for left in [true, false] {
                        let mut g = hang(shape, 4, 8);
                        for _ in 0..turns {
                            g.spin(d);
                        }
                        while g.shift(if left { -1 } else { 1 }) {}
                        g.now.y = g.rest();
                        for _ in 0..12 {
                            assert!(g.spin(d), "{shape:?} is stuck");
                            assert!(g.rest() - g.now.y <= 2, "{shape:?} climbs");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn classic_crates_are_the_seven_shapes_of_four() {
        let mut g = Game::new(Mode::Calm, Crates::Classic, 7);
        let mut seen = Vec::new();
        for _ in 0..70 {
            assert_eq!(g.now.cells.len(), 4);
            seen.push(g.now.shape);
            g.next();
        }
        for bag in seen.chunks(7) {
            for s in Crates::Classic.bag() {
                assert!(bag.contains(s));
            }
        }
        // They are kept in a saved game, and old saved games have Keel's own.
        let text = g.to_text();
        assert_eq!(Game::from_text(&text), Some(g));
        let old = Game::new(Mode::Calm, Crates::Keel, 7);
        assert_eq!(Game::from_text(&old.to_text().replace("shapes=keel\n", "")), Some(old));
    }

    #[test]
    fn weight_near_the_hull_tips_her_more() {
        let mut near = Game::new(Mode::Calm, Crates::Keel, 1);
        near.hold[H - 1][5] = Some(Cargo { good: Good::Iron, id: 1 });
        let mut far = Game::new(Mode::Calm, Crates::Keel, 1);
        far.hold[H - 1][0] = Some(Cargo { good: Good::Iron, id: 1 });
        assert!(far.lean() < near.lean() && near.lean() < 0.0);
        assert!((far.lean() + 4.0 * 5.5 / 100.0).abs() < 1e-6);
    }

    /// A game with the bottom rows full apart from the last three squares.
    fn nearly(rows: usize) -> Game {
        let mut g = Game::new(Mode::Calm, Crates::Keel, 1);
        for y in H - rows..H {
            for x in 0..W - 3 {
                g.hold[y][x] = Some(Cargo { good: Good::Tea, id: 9 });
            }
        }
        let cells = Shape::Bar.cells();
        g.now = Hanging { shape: Shape::Bar, good: Good::Tea, cells, x: W as i32 - 3, y: -1 };
        g
    }

    #[test]
    fn a_full_row_is_stowed_and_counts_double_on_an_even_keel() {
        let mut g = nearly(1);
        let will = g.lean_with();
        g.now.y = g.rest();
        let out = g.land();
        assert_eq!(out.rows, vec![H - 1]);
        assert!(out.even);
        assert_eq!((out.points, g.score, g.rows, g.even), (200, 203, 1, 1));
        assert_eq!(g.lean(), will);
        assert!(g.hold.iter().flatten().all(|c| c.is_none()));
    }

    #[test]
    fn six_rows_earn_a_throw_up_to_five() {
        let mut g = nearly(1);
        g.rows = 5;
        g.now.y = g.rest();
        assert!(g.land().port);
        assert_eq!((g.overboard, g.port()), (4, 2));
        let mut g = nearly(1);
        (g.rows, g.overboard) = (5, 5);
        g.now.y = g.rest();
        g.land();
        assert_eq!(g.overboard, 5);
    }

    #[test]
    fn throws_run_out() {
        let mut g = Game::new(Mode::Calm, Crates::Keel, 3);
        assert!(g.throw_over() && g.throw_over() && g.throw_over());
        assert!(!g.throw_over());
        assert_eq!(g.crates, 0);
    }

    #[test]
    fn calm_gives_two_crates_to_put_her_right() {
        let mut g = Game::new(Mode::Calm, Crates::Keel, 5);
        for y in H - 6..H {
            // 24 a row at the right-hand side: a lean of 1.32 in all.
            g.hold[y][11] = Some(Cargo { good: Good::Iron, id: 1 });
        }
        assert!(g.lean() > 1.0 && g.lean() < 1.7);
        let drop = |g: &mut Game| {
            g.now = Hanging { shape: Shape::Bar, good: Good::Tea, cells: Shape::Bar.cells(), x: 5, y: 0 };
            g.now.y = g.rest();
            g.land();
        };
        drop(&mut g);
        assert_eq!(g.crates_to_right_her(), Some(2));
        drop(&mut g);
        assert_eq!(g.crates_to_right_her(), Some(1));
        drop(&mut g);
        assert_eq!(g.over, Some(Over::Capsized));
    }

    #[test]
    fn saved_games_come_back_and_damaged_ones_do_not() {
        let mut g = Game::new(Mode::Storm, Crates::Keel, 77);
        for d in [-1, 1, -1, 1, 1, -1] {
            g.shift(d * 3);
            g.spin(1);
            g.now.y = g.rest();
            g.land();
        }
        let text = g.to_text();
        assert_eq!(Game::from_text(&text), Some(g.clone()));
        // One from a version with a lower hold has the same cargo at the bottom.
        let mut old = Game::with_height(OLD_H, Mode::Storm, Crates::Keel, 77);
        old.now.y = old.rest();
        old.land();
        for y in [old.now.y, 3] {
            old.now.y = y;
            let new = Game::from_text(&old.to_text()).unwrap();
            assert_eq!(new.hold.len(), H);
            assert_eq!(new.hold[H - OLD_H..], old.hold[..]);
            assert_eq!((new.lean(), new.lean_with()), (old.lean(), old.lean_with()));
        }
        assert_eq!(Game::from_text(""), None);
        assert_eq!(Game::from_text(&text.replace("mode=storm", "mode=tidal")), None);
        assert_eq!(Game::from_text(&text.replacen("row=", "raw=", 1)), None);
        assert_eq!(Game::from_text(&text.replacen("x=", "x=40", 1)), None);
        // Cut off anywhere, it must not crash.
        for n in 0..text.len() {
            let _ = Game::from_text(&text[..n]);
        }
    }
}
