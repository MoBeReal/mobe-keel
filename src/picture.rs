//! The picture: sky, sea, the ship seen from the end with her hold cut open, the cargo
//! and the crane; the gauge at the top and the column at the right. The surfaces are made
//! in src/art.rs, and the sky, coast and water in src/scene.rs.

use crate::art::{art, joins};
use crate::cat::{draw_cat, draw_snores, Mood};
use crate::play::{middle, water_line, Act, Play, Speck, CHEER, PIVOT, TILT};
use crate::scene::{drops, lightning, rain, smoothstep, Backdrop, Light, Quality};
use crate::settings::Paint;
use crate::touch;
use crate::ui::*;
use macroquad::prelude::*;
use mobe_keel::engine::{extent, Cells, Good, Hold, Mode, Over, H, W};
use std::f32::consts::PI;

const WOOD: Color = rgb(0xb27a50);
const ROPE: Color = rgb(0xc9a878);
const ROPE_DARK: Color = rgb(0x6e4c33);
const CREAM: Color = rgb(0xfff3e6);
const HOLD: Color = rgb(0x1f4c5e);
const LAMP: Color = rgb(0xffe9a8);
const FLAG: Color = rgb(0xffd84d);
const STEEL: Color = rgb(0x31434f);

/// The bottom of the hold, in its own coordinates.
const FLOOR: f32 = H as f32;
/// The water she floats in, behind her.
const SEA: f32 = FLOOR * 0.75;
/// How far under that the near water is.
const NEAR: f32 = water_line(0.0) - SEA;
/// Where her sides begin to curve in to the keel.
const BILGE: f32 = FLOOR - 2.2;
/// The round windows in her sides.
const WINDOWS: [f32; 4] = [4.1, 6.9, 9.7, 12.5];

/// Where things are in the window.
pub struct View {
    /// The part of the window for the ship: under the header, left of the column.
    pub ship: Area,
    pub column: Area,
    /// Higher than wide, on a phone: the column lies on its side under the gauge.
    pub tall: bool,
    /// The buttons for the fingers.
    pub buttons: Vec<(Act, Area)>,
    pub paint: Paint,
    /// Pixels for one square of the hold.
    unit: f32,
    /// The top of the hold's own coordinates: the middle of the hold across, y = 0.
    centre: f32,
    top: f32,
    /// The size of fixed things.
    u: f32,
}

impl View {
    /// With `alone`, the ship has the whole window, as behind the first menu. `buttons` is
    /// for a touch screen.
    pub fn new(ui: &Ui, alone: bool, paint: Paint, buttons: bool) -> View {
        let u = ui.u;
        let (sw, sh) = (screen_width(), screen_height());
        let buttons = touch::on() && buttons && !alone;
        if touch::on() && sh > sw && !alone {
            return View::tall(ui, paint, buttons);
        }
        let column =
            Area { x: sw - 188.0 * u, y: ui.header_h + 12.0 * u, w: 176.0 * u, h: sh - ui.header_h - 24.0 * u };
        let ship = Area { x: 0.0, y: ui.header_h, w: if alone { sw } else { column.x }, h: sh - ui.header_h };
        let gauge = 66.0 * u;
        let tall = FLOOR + 8.6; // from the flags to under her keel
        let unit = (ship.w / 18.0).min((ship.h - gauge) / tall);
        let spare = (ship.h - gauge - unit * tall).max(0.0);
        let top = ship.y + gauge + spare * 0.6 + unit * 6.0;
        let mut v =
            View { ship, column, tall: false, buttons: Vec::new(), paint, unit, centre: ship.x + ship.w / 2.0, top, u };
        if buttons {
            v.buttons = v.side_buttons();
        }
        v
    }

    /// For a phone: everything above and below the ship, which gets as much as possible.
    fn tall(ui: &Ui, paint: Paint, buttons: bool) -> View {
        let u = ui.u;
        let (sw, sh) = (screen_width(), screen_height());
        let ship = Area { x: 0.0, y: ui.header_h, w: sw, h: sh - ui.header_h };
        let column = Area { x: 8.0 * u, y: ship.y + 66.0 * u, w: sw - 16.0 * u, h: 72.0 * u };
        let from = column.y + column.h + 6.0 * u;
        let row = Area { x: 8.0 * u, y: sh - 72.0 * u, w: sw - 16.0 * u, h: 64.0 * u };
        let to = if buttons { row.y } else { sh };
        // From the beam of the crane to just under the hold: her keel may be hidden.
        let tall = FLOOR + 5.8;
        let unit = (sw / 16.0).min((to - from) / tall);
        let top = from + (to - from - unit * tall) * 0.6 + unit * 5.1;
        let mut out = Vec::new();
        if buttons {
            let gap = 6.0 * u;
            let w = (row.w - 4.0 * gap) / 5.0;
            for (i, act) in [Act::Left, Act::Right, Act::Down, Act::Turn, Act::Drop].into_iter().enumerate() {
                out.push((act, Area { x: row.x + i as f32 * (w + gap), w, ..row }));
            }
        }
        View { ship, column, tall: true, buttons: out, paint, unit, centre: sw / 2.0, top, u }
    }

    /// For a tablet: under the left thumb and, below the column, under the right one.
    fn side_buttons(&self) -> Vec<(Act, Area)> {
        let (u, c) = (self.u, self.column);
        let (size, gap) = (80.0 * u, 8.0 * u);
        let low = c.y + c.h - size;
        let at =
            |i: f32, up: f32| Area { x: 14.0 * u + i * (size + gap), y: low - up * (size + gap), w: size, h: size };
        // Beside each other if that leaves the ship free.
        let free = self.centre - 8.0 * self.unit;
        let lower = if at(2.0, 0.0).x + size < free { at(2.0, 0.0) } else { at(0.5, 1.0) };
        let w = (c.w - gap) / 2.0;
        let top = (throw_button(self).grown(gap).y + throw_button(self).h + 2.0 * gap).min(c.y + c.h - 50.0 * u);
        let right = Area { x: c.x, y: top, w, h: (c.y + c.h - top).min(130.0 * u) };
        let right = Area { y: c.y + c.h - right.h, ..right };
        vec![
            (Act::Left, at(0.0, 0.0)),
            (Act::Right, at(1.0, 0.0)),
            (Act::Down, lower),
            (Act::Turn, right),
            (Act::Drop, Area { x: c.x + w + gap, ..right }),
        ]
    }

    /// Pixels for one square of the hold.
    pub fn square(&self) -> f32 {
        self.unit
    }

    /// The middle of the ship, across the window.
    pub fn middle(&self) -> f32 {
        self.centre
    }

    /// Where a finger moves the crate: everywhere under the gauge, and under the column if
    /// it lies on its side.
    pub fn field(&self) -> Area {
        let top = if self.tall { self.column.y + self.column.h } else { self.ship.y + 66.0 * self.u };
        Area { y: top, h: self.ship.y + self.ship.h - top, ..self.ship }
    }

    /// The middle of where messages go, down the window: on the water, or on a phone at
    /// the crane, where they hide no cargo.
    pub fn note_at(&self, height: f32) -> f32 {
        if self.tall {
            self.column.y + self.column.h + 6.0 * self.u + height / 2.0
        } else {
            self.ship.y + self.ship.h - 44.0 * self.u + height / 2.0
        }
    }

    fn sea(&self) -> f32 {
        self.top + self.unit * SEA
    }

    /// A pen in the hold's coordinates, for a ship that isn't leaning.
    fn level(&self) -> Pen {
        Pen::new(vec2(self.centre, self.top), self.unit, 0.0).moved(-(W as f32) / 2.0, 0.0)
    }
}

// ----- Crates --------------------------------------------------------------------

/// A whole crate, with its top left corner at the pen.
pub fn draw_crate(pen: &Pen, cells: &[(i32, i32)], good: Good, tint: Color) {
    for &(x, y) in cells {
        art().square(pen, x as f32, y as f32, good, joins(|a, b| cells.contains(&(a, b)), x, y), 1.0, tint);
    }
}

fn cast_crate(pen: &Pen, cells: &[(i32, i32)], dark: f32) {
    for &(x, y) in cells {
        art().cast(pen, x as f32, y as f32, 1.0, dark);
    }
}

/// A crate centred at a point on the screen.
pub fn draw_crate_at(at: Vec2, size: f32, cells: &[(i32, i32)], good: Good) {
    let (w, h) = middle(cells);
    let pen = Pen::new(at, size, 0.0).moved(-w, -h);
    cast_crate(&pen.moved(0.05, 0.12), cells, 0.35);
    draw_crate(&pen, cells, good, WHITE);
}

/// Everything in the hold. `place` gives each square a shift down and a size.
fn draw_hold(pen: &Pen, hold: &Hold, tint: Color, place: impl Fn(usize, usize) -> (f32, f32)) {
    let squares = || {
        hold.iter()
            .enumerate()
            .flat_map(|(y, row)| row.iter().enumerate().filter_map(move |(x, cargo)| cargo.map(|c| (x, y, c))))
    };
    for (x, y, _) in squares() {
        let (down, size) = place(x, y);
        if size > 0.0 {
            art().cast(pen, x as f32 + 0.10, y as f32 + down + 0.14, size, 0.42);
        }
    }
    for (x, y, c) in squares() {
        let (down, size) = place(x, y);
        if size <= 0.0 {
            continue;
        }
        let same = |a: i32, b: i32| {
            (0..W as i32).contains(&a)
                && (0..H as i32).contains(&b)
                && hold[b as usize][a as usize].is_some_and(|o| o.id == c.id)
        };
        // No two crates are quite the same shade.
        let shade = 0.93 + 0.07 * (c.id as f32 * 0.618_034).fract();
        let j = joins(same, x as i32, y as i32);
        art().square(pen, x as f32, y as f32 + down, c.good, j, size, darker(tint, shade));
    }
}

// ----- The ship --------------------------------------------------------------------

/// Half her width at each height, from the deck to the keel, with the paint below it.
fn hull_outline(paint: Paint) -> Vec<(f32, f32, Color)> {
    // Below the water line every ship but the red one keeps the usual dull red.
    let (hull, low) = match paint {
        Paint::Red => (rgb(0xff5a36), rgb(0xb93418)),
        Paint::Blue => (rgb(0x3a86d8), rgb(0x8e3322)),
        Paint::Green => (rgb(0x3da56c), rgb(0x8e3322)),
        Paint::Yellow => (rgb(0xf6b52c), rgb(0x9c3820)),
    };
    let side = |y: f32| 7.7 - 0.4 * (y - 2.0) / (BILGE - 2.0);
    let mut out = vec![
        (2.0, side(2.0), hull),
        (2.45, side(2.45), hull),
        (SEA - 0.4, side(SEA - 0.4), CREAM),
        (SEA - 0.05, side(SEA - 0.05), low),
        (BILGE, side(BILGE), low),
    ];
    let n = 24;
    for i in 1..=n {
        // The turn of the bilge: a curve from the side round to the bottom.
        let t = i as f32 / n as f32;
        let curve = |a: f32, b: f32, c: f32| (1.0 - t).powi(2) * a + 2.0 * t * (1.0 - t) * b + t * t * c;
        out.push((curve(BILGE, FLOOR + 1.2, FLOOR + 1.5), curve(7.3, 7.0, 3.2), low));
    }
    out.extend([(FLOOR + 1.7, 0.5, low), (FLOOR + 2.7, 0.35, low)]);
    out
}

/// How the ship looks at the moment.
#[derive(Clone, Copy)]
pub struct Dress {
    /// Multiplies her colours.
    pub tint: Color,
    pub lamps: f32,
    /// The lean on the screen, so that what hangs can hang straight, and a swing on top.
    pub angle: f32,
    pub t: f32,
    pub paint: Paint,
}

/// What years at sea have left on her sides: an anchor, depth marks, rust and weed.
fn draw_fittings(p: &Pen, d: Dress) {
    let mid = W as f32 / 2.0;
    let steel = multiply(rgb(0x2c3a45), d.tint);
    let bright = multiply(rgb(0x5d7080), d.tint);
    let rust = |a: f32| with_alpha(multiply(rgb(0x5a1c0a), d.tint), a);
    let side_at = |y: f32| 7.7 - 0.4 * (y - 2.0) / (BILGE - 2.0);
    for side in [-1.0f32, 1.0] {
        // Rust runs down from the windows.
        for (y, x, long) in [(0.32, 0.14, 0.9), (0.30, -0.12, 0.55), (3.12, -0.10, 0.6), (5.92, 0.12, 0.8)] {
            let y = WINDOWS[0] + y;
            let x = mid + side * (6.98 - 0.02 * y) + x;
            let q = [(x - 0.05, y), (x + 0.05, y), (x + 0.02, y + long), (x - 0.02, y + long)];
            p.shaded(q, [rust(0.5), rust(0.5), rust(0.0), rust(0.0)]);
        }
        // Weed at the water line.
        let weed = |a: f32| with_alpha(multiply(rgb(0x1f3d20), d.tint), a);
        let line = SEA - 0.05;
        let (outer, inner, end) = (side_at(line), 6.3, line + 0.75);
        let q = [
            (mid + side * outer, line),
            (mid + side * inner, line),
            (mid + side * inner, end),
            (mid + side * side_at(end), end),
        ];
        p.shaded(q, [weed(0.55), weed(0.55), weed(0.0), weed(0.0)]);
        // Depth marks on her right, every other one longer, and the anchor on her left.
        for i in 0..if side > 0.0 { 7 } else { 0 } {
            let y = SEA - 1.9 + i as f32 * 0.22;
            let long = if i % 2 == 0 { 0.26 } else { 0.15 };
            let x = side_at(y) - 0.14;
            p.rect(mid + x - long, y, long, 0.055, with_alpha(multiply(CREAM, d.tint), 0.85));
        }
        if side > 0.0 {
            continue;
        }
        // Hung up under the lower window: a shadow, the iron, and light on it.
        let (x, top) = (mid - 6.88, SEA - 1.88);
        for (o, c) in [(0.05, with_alpha(BLACK, 0.35)), (0.0, steel)] {
            let (x, y) = (x + o, top + o);
            p.line(x, y, x, y + 1.08, 0.11, c);
            p.line(x - 0.22, y + 0.20, x + 0.22, y + 0.20, 0.08, c);
            let n = 10;
            let arm = |i: i32| {
                let a = PI * (0.12 + 0.76 * i as f32 / n as f32);
                (x + 0.40 * a.cos(), y + 0.68 + 0.40 * a.sin())
            };
            for i in 0..n {
                let (a, b) = (arm(i), arm(i + 1));
                p.line(a.0, a.1, b.0, b.1, 0.10, c);
            }
            for k in [-1.0, 1.0] {
                p.triangle([(x + k * 0.48, y + 0.90), (x + k * 0.24, y + 0.80), (x + k * 0.44, y + 0.60)], c);
            }
            p.disc(x, y, 0.12, c);
        }
        p.disc(x, top, 0.055, bright);
        p.line(x - 0.025, top + 0.18, x - 0.025, top + 1.0, 0.025, bright);
    }
}

/// The ship seen from the end: the hold is a slice through her.
fn draw_ship(p: &Pen, d: Dress) {
    let w = W as f32;
    let mid = w / 2.0;
    let wood = |k: f32| darker(multiply(WOOD, d.tint), k);
    let steel = multiply(STEEL, d.tint);

    // Two flags, streaming.
    for x in [-0.5, w + 0.5] {
        p.rect(x - 0.05, -5.90, 0.10, 1.0, steel);
        p.disc(x, -5.95, 0.11, multiply(FLAG, d.tint));
        let n = 8;
        let at = |i: i32| {
            let k = i as f32 / n as f32;
            (x + 0.05 + 1.45 * k, -5.56 + (d.t * 4.2 - k * 5.0).sin() * 0.13 * k, 0.33 * (1.0 - k))
        };
        for i in 0..n {
            let ((x0, y0, h0), (x1, y1, h1)) = (at(i), at(i + 1));
            let shade = |i: i32| {
                let k = i as f32 / n as f32;
                darker(multiply(FLAG, d.tint), 0.92 + 0.14 * (d.t * 4.2 - k * 5.0).cos())
            };
            let (a, b) = (shade(i), shade(i + 1));
            p.shaded([(x0, y0 - h0), (x1, y1 - h1), (x1, y1 + h1), (x0, y0 + h0)], [a, b, b, a]);
        }
    }
    // The crane's posts and beam.
    for x in [-0.75, w + 0.25] {
        p.planks(Area { x, y: -4.7, w: 0.5, h: 7.5 }, 0.5, true, wood(1.12), wood(0.62));
    }
    for side in [-1.0, 1.0] {
        // Braces in the corners.
        let x = |k: f32| mid + side * (mid + 0.25 - k);
        p.quad([(x(0.0), -3.35), (x(0.0), -3.75), (x(0.95), -4.6), (x(0.55), -4.6)], wood(0.55));
    }
    p.planks(Area { x: -1.75, y: -5.0, w: w + 3.5, h: 0.45 }, 0.45, false, wood(1.15), wood(0.70));
    p.rect(-1.75, -4.57, w + 3.5, 0.05, wood(0.35));
    for x in [-0.8, w + 0.2] {
        p.rect(x, -5.05, 0.6, 0.55, steel);
        for (a, b) in [(0.13, 0.13), (0.47, 0.13), (0.13, 0.42), (0.47, 0.42)] {
            p.disc(x + a, -5.05 + b, 0.04, multiply(rgb(0x8fa3b0), d.tint));
        }
    }

    // The hull: painted plates, darker towards her sides, where she curves away.
    for pair in hull_outline(d.paint).windows(2) {
        let ((y0, h0, paint), (y1, h1, _)) = (pair[0], pair[1]);
        let paint = multiply(paint, d.tint);
        // Under water it is darker.
        let depth = |y: f32| 1.0 - 0.30 * ((y - SEA) / (FLOOR + 2.0 - SEA)).clamp(0.0, 1.0);
        let across = [(1.0, 0.60), (0.955, 0.98), (0.91, 1.14), (0.83, 0.84), (0.0, 0.62)];
        for side in [-1.0, 1.0] {
            // The sun is on the right.
            let sun = if side > 0.0 { 1.05 } else { 0.90 };
            for k in across.windows(2) {
                let ((a, la), (b, lb)) = (k[0], k[1]);
                let q = [
                    (mid + side * h0 * a, y0),
                    (mid + side * h0 * b, y0),
                    (mid + side * h1 * b, y1),
                    (mid + side * h1 * a, y1),
                ];
                let c = |l: f32, y: f32| darker(paint, l * sun * depth(y));
                let colors = [c(la, y0), c(lb, y0), c(lb, y1), c(la, y1)];
                p.textured(q, q.map(|(x, y)| (x / 5.0, y / 5.0)), &art().paint, colors);
            }
        }
    }
    // The rail, and round windows on either side.
    for side in [-1.0f32, 1.0] {
        let x = if side < 0.0 { mid - 7.9 } else { mid + 6.35 };
        p.planks(Area { x, y: 1.78, w: 1.55, h: 0.34 }, 0.34, false, wood(1.25), wood(0.85));
        p.rect(x, 2.12, 1.55, 0.14, with_alpha(BLACK, 0.25));
        for y in WINDOWS {
            let x = mid + side * (6.98 - 0.02 * y);
            p.disc(x, y, 0.36, multiply(rgb(0x7d3a22), d.tint));
            p.disc(x, y - 0.02, 0.33, multiply(rgb(0xe8b65a), d.tint));
            p.disc(x, y, 0.23, mix_color(multiply(rgb(0x1f4254), d.tint), rgb(0xffcf73), d.lamps));
            p.ellipse(x - 0.07, y - 0.08, 0.09, 0.045, -0.7, with_alpha(WHITE, 0.55));
            if d.lamps > 0.05 {
                art().shine(p.point(x, y), p.scale * 0.95, with_alpha(rgb(0xffb850), 0.55 * d.lamps));
            }
        }
    }

    draw_fittings(p, d);

    // The hold: a timber frame round a back wall of dark planks.
    p.planks(Area { x: -0.35, y: -0.1, w: 0.36, h: FLOOR + 0.45 }, 0.36, true, wood(0.80), wood(1.05));
    p.planks(Area { x: w - 0.01, y: -0.1, w: 0.36, h: FLOOR + 0.45 }, 0.36, true, wood(1.05), wood(0.66));
    p.planks(Area { x: -0.35, y: FLOOR - 0.01, w: w + 0.7, h: 0.36 }, 0.36, false, wood(1.0), wood(0.60));
    // Iron straps hold the corners together.
    for (x, right) in [(-0.38, false), (w + 0.38, true)] {
        let dir = if right { -1.0 } else { 1.0 };
        let strap = |ax: f32, ay: f32, bx: f32, by: f32| {
            p.rect((x + dir * ax).min(x + dir * bx), ay, (bx - ax).abs(), by - ay, steel);
        };
        strap(0.0, FLOOR - 0.90, 0.42, FLOOR + 0.38);
        strap(0.0, FLOOR - 0.04, 1.30, FLOOR + 0.38);
        for (bx, by) in [(0.21, -0.70), (0.21, -0.30), (0.21, 0.17), (0.70, 0.17), (1.10, 0.17)] {
            p.disc(x + dir * bx, FLOOR + by, 0.055, multiply(rgb(0x8fa3b0), d.tint));
        }
    }
    let wall = multiply(HOLD, mix_color(d.tint, WHITE, 0.35));
    p.planks(Area { x: 0.0, y: -0.1, w, h: FLOOR + 0.1 }, 1.0, true, darker(wall, 0.86), darker(wall, 0.86));
    // Ribs, and shade in the corners.
    for x in [3.0, 9.0] {
        p.shaded(
            [(x - 0.16, -0.1), (x + 0.16, -0.1), (x + 0.16, FLOOR), (x - 0.16, FLOOR)],
            [
                with_alpha(darker(wall, 1.5), 0.40),
                with_alpha(BLACK, 0.18),
                with_alpha(BLACK, 0.18),
                with_alpha(darker(wall, 1.5), 0.25),
            ],
        );
    }
    let (shade, clear) = (Color::new(0.0, 0.03, 0.06, 0.62), Color::new(0.0, 0.03, 0.06, 0.0));
    p.shaded([(0.0, -0.1), (1.1, -0.1), (1.1, FLOOR), (0.0, FLOOR)], [shade, clear, clear, shade]);
    p.shaded([(w, -0.1), (w - 1.1, -0.1), (w - 1.1, FLOOR), (w, FLOOR)], [shade, clear, clear, shade]);
    p.shaded([(0.0, FLOOR / 2.0), (w, FLOOR / 2.0), (w, FLOOR), (0.0, FLOOR)], [clear, clear, shade, shade]);
    p.shaded(
        [(0.0, -0.1), (w, -0.1), (w, 0.7), (0.0, 0.7)],
        [with_alpha(shade, 0.45), with_alpha(shade, 0.45), clear, clear],
    );
    if d.lamps > 0.02 {
        // Lamplight falls in from above.
        let warm = |a: f32| with_alpha(rgb(0xff9c40), a * d.lamps);
        let q = [(0.0, -0.1), (w, -0.1), (w, 7.5), (0.0, 7.5)];
        p.shaded(q, [warm(0.20), warm(0.20), warm(0.0), warm(0.0)]);
    }
    // The keel line, dashed.
    for i in 0..(FLOOR / 0.6) as i32 {
        p.rect(mid - 0.03, i as f32 * 0.6 + 0.1, 0.06, 0.3, with_alpha(FLAG, 0.42));
    }
    // A lantern at each end of the beam, hanging straight down whatever she does.
    for x in [-1.5, w + 1.5] {
        let swing = -d.angle + (d.t * 1.7 + x).sin() * 0.05;
        let l = p.inner(x, -4.55, 1.0, swing);
        l.rect(-0.025, 0.0, 0.05, 0.4, steel);
        l.triangle([(-0.27, 0.58), (0.27, 0.58), (0.0, 0.33)], steel);
        let glass = mix_color(multiply(rgb(0xcfe3e4), d.tint), rgb(0xffdc84), 0.25 + 0.75 * d.lamps);
        l.quad([(-0.20, 0.58), (0.20, 0.58), (0.16, 1.05), (-0.16, 1.05)], glass);
        l.ellipse(0.0, 0.86, 0.06, 0.13, 0.0, mix_color(glass, WHITE, 0.8));
        for x in [-0.20, -0.02, 0.155] {
            l.rect(x, 0.58, 0.04, 0.47, steel);
        }
        l.rect(-0.22, 1.03, 0.44, 0.11, steel);
        if d.lamps > 0.02 {
            let at = l.point(0.0, 0.82);
            art().shine(at, p.scale * 1.1, with_alpha(rgb(0xffe0a0), 0.85 * d.lamps));
            art().shine(at, p.scale * 4.2, with_alpha(rgb(0xffa848), 0.38 * d.lamps));
        }
    }
}

/// Lamplight on the columns below the hanging crate, and where it would rest.
fn draw_landing(p: &Pen, play: &Play) {
    let now = &play.game.now;
    let rest = play.game.rest();
    let half = middle(&now.cells).1;
    let glow = |a: f32| with_alpha(LAMP, a);
    // The crate itself, faintly, where it would come to rest.
    let ghost: Vec<(i32, i32)> = now.cells.iter().copied().filter(|c| rest + c.1 >= 0).collect();
    if play.y - half + 0.2 < rest as f32 {
        draw_crate(&p.moved(now.x as f32, rest as f32), &ghost, now.good, with_alpha(WHITE, 0.36));
        // With an outline, which shows up on any cargo and in any light.
        let has = |x: i32, y: i32| ghost.contains(&(x, y));
        let t = 0.05;
        for &(x, y) in &ghost {
            let (left, top) = ((now.x + x) as f32, (rest + y) as f32);
            let edges = [
                (has(x - 1, y), (0.0, 0.0, t, 1.0)),
                (has(x + 1, y), (1.0 - t, 0.0, t, 1.0)),
                (has(x, y - 1), (0.0, 0.0, 1.0, t)),
                (has(x, y + 1), (0.0, 1.0 - t, 1.0, t)),
            ];
            for (_, (dx, dy, w, h)) in edges.into_iter().filter(|e| !e.0) {
                p.rect(left + dx, top + dy, w, h, with_alpha(LAMP, 0.6));
            }
        }
    }
    for x in 0..W as i32 {
        let Some(low) = now.cells.iter().filter(|c| c.0 == x).map(|c| c.1 + 1).max() else { continue };
        let from = (play.y - half + low as f32).max(0.0);
        let to = (rest + low) as f32;
        let left = (now.x + x) as f32;
        if to > from {
            let q = [(left, from), (left + 1.0, from), (left + 1.0, to), (left, to)];
            p.shaded(q, [glow(0.05), glow(0.05), glow(0.20), glow(0.20)]);
        }
        if to > 0.0 {
            p.rect(left + 0.05, to - 0.105, 0.90, 0.09, LAMP);
        }
    }
}

fn draw_rope(p: &Pen, a: (f32, f32), b: (f32, f32), thick: f32, tint: Color) {
    p.line(a.0, a.1, b.0, b.1, thick, multiply(ROPE_DARK, tint));
    p.line(a.0, a.1, b.0, b.1, thick * 0.55, multiply(ROPE, tint));
    // The twist.
    let long = (b.0 - a.0).hypot(b.1 - a.1);
    let n = (long / 0.16) as i32;
    let (dx, dy) = ((b.0 - a.0) / long.max(1e-3), (b.1 - a.1) / long.max(1e-3));
    for i in 0..n {
        let k = (i as f32 + 0.5) * 0.16;
        let (x, y) = (a.0 + dx * k, a.1 + dy * k);
        let (s, t) = (thick * 0.36, 0.05);
        p.line(
            x + dy * s - dx * t,
            y - dx * s - dy * t,
            x - dy * s + dx * t,
            y + dx * s + dy * t,
            0.03,
            multiply(ROPE_DARK, tint),
        );
    }
}

fn draw_crane(p: &Pen, play: &Play, tint: Color, load: Color) {
    let now = &play.game.now;
    let (w, h) = middle(&now.cells);
    let (x, y) = (play.x, play.y);
    let steel = |k: f32| darker(multiply(STEEL, tint), k);
    let hang = p.inner(x, -4.6, 1.0, play.swing * (1.0 - (y + 4.6) / 36.0));
    // From here on, everything that swings is drawn with `hang`, from the trolley down.
    let q = hang.moved(-x, 4.6);
    let turned = q.inner(x, y, 1.0, play.a).moved(-w, -h);
    cast_crate(&q.inner(x + 0.22, y + 0.34, 1.0, play.a).moved(-w, -h), &now.cells, 0.30);
    if let Some(f) = &play.fall {
        // Streaks above a crate that's been let go: longer as it gets faster.
        let long = ((y - f.from) * 0.7).min(3.5);
        for c in now.cells.iter().filter(|c| !now.cells.contains(&(c.0, c.1 - 1))) {
            let (left, top) = (x - w + c.0 as f32, y - h + c.1 as f32);
            let (none, some) = (with_alpha(LAMP, 0.0), with_alpha(LAMP, 0.34));
            let q = [(left + 0.12, top - long), (left + 0.88, top - long), (left + 0.96, top), (left + 0.04, top)];
            p.shaded(q, [none, none, some, some]);
        }
    }
    if play.fall.is_none() {
        // The rope, the hook, and the sling round the crate.
        let hook = (y - h - 0.7).max(-4.3);
        draw_rope(&q, (x, -4.6), (x, hook), 0.12, tint);
        for side in [-1.0, 1.0] {
            // Down to the top square at that end, which can be lower than the crate's top.
            let end = if side < 0.0 { 0 } else { extent(&now.cells).0 - 1 };
            let low = now.cells.iter().filter(|c| c.0 == end).map(|c| c.1).min().unwrap_or(0) as f32;
            draw_rope(&q, (x, hook + 0.05), (x + side * w * 0.6, y - h + 0.1 + low), 0.09, tint);
        }
        q.rect(x - 0.13, hook - 0.28, 0.26, 0.24, multiply(CORAL, tint));
        q.rect(x - 0.13, hook - 0.28, 0.08, 0.24, with_alpha(WHITE, 0.30));
        q.disc(x, hook + 0.03, 0.13, steel(1.3));
        q.disc(x, hook + 0.03, 0.055, steel(0.5));
    }
    // The trolley on its wheels.
    p.quad([(x - 0.62, -5.30), (x + 0.62, -5.30), (x + 0.48, -4.40), (x - 0.48, -4.40)], steel(0.85));
    p.shaded(
        [(x - 0.62, -5.30), (x + 0.62, -5.30), (x + 0.58, -5.05), (x - 0.58, -5.05)],
        [steel(1.9), steel(1.6), steel(1.0), steel(1.1)],
    );
    for side in [-0.33, 0.33] {
        p.disc(x + side, -5.0, 0.17, steel(0.45));
        p.disc(x + side, -5.0, 0.12, multiply(rgb(0x93a7b3), tint));
        let (s, c) = (x * 6.0).sin_cos();
        p.line(x + side - c * 0.1, -5.0 - s * 0.1, x + side + c * 0.1, -5.0 + s * 0.1, 0.045, steel(0.6));
    }
    p.rect(x - 0.12, -4.68, 0.24, 0.20, multiply(FLAG, tint));
    draw_crate(&turned, &now.cells, now.good, load);
    // It brightens just before it stays where it is.
    let soon = play.resting();
    if soon > 0.0 {
        for &(cx, cy) in &now.cells {
            let at = turned.point(cx as f32 + 0.5, cy as f32 + 0.5);
            art().shine(at, p.scale * 1.05, with_alpha(LAMP, 0.36 * soon * soon));
        }
    }
}

fn draw_bits(p: &Pen, play: &Play, water: bool) {
    for b in play.bits.iter().filter(|b| matches!(b.kind, Speck::Water | Speck::Star(_)) == water) {
        let at = p.point(b.x, b.y);
        let r = b.r * p.scale;
        match b.kind {
            Speck::Dust => {
                // Puffs that grow and thin out.
                let k = 1.0 + (b.life - b.t) * 3.4;
                art().puff(at, r * 3.0 * k, r * 2.4 * k, with_alpha(rgb(0xd9d2c0), 0.75 * (b.t / b.life)));
            }
            Speck::Gold => {
                let a = (b.t * 3.0).clamp(0.0, 1.0);
                art().shine(at, r * 4.0, with_alpha(rgb(0xffc850), 0.75 * a));
                p.inner(b.x, b.y, 1.0, b.t * 5.0).spark(b.r * (0.6 + a), with_alpha(rgb(0xfff6d8), a));
            }
            Speck::Leaf | Speck::Chip | Speck::Paper => {
                let a = (b.t * 4.0).clamp(0.0, 1.0);
                // Each tumbles in its own way.
                let own = (b.life * 977.0).fract();
                let turn = b.t * (6.0 + 7.0 * own) + own * 6.0;
                let q = p.inner(b.x, b.y, b.r, turn);
                let paper = [rgb(0xffd84d), rgb(0xff5a36), rgb(0x3fbf8a), rgb(0xfff3e6), rgb(0x5cc4e8)];
                let color = match b.kind {
                    Speck::Leaf => rgb(0x93a23a),
                    Speck::Chip => rgb(0xe6a066),
                    _ => paper[(own * 5.0) as usize % 5],
                };
                let flat = 0.35 + 0.65 * (turn * 1.7).cos().abs();
                if b.kind == Speck::Leaf {
                    q.ellipse(0.0, 0.0, 1.1, 0.5 * flat, 0.0, with_alpha(color, a));
                } else {
                    q.rect(-1.0, -0.5 * flat, 2.0, flat, with_alpha(darker(color, 0.7 + 0.35 * flat), a));
                }
            }
            Speck::Star(hue) => {
                let k = b.t / b.life;
                let c = [rgb(0xffd060), rgb(0xff6a5a), rgb(0x6ad8ff), rgb(0x8dff9a), rgb(0xe08bff)][hue as usize % 5];
                // A streak that thins out behind, and a small bright head that twinkles at the end.
                let (dx, dy) = b.speed();
                let tail = p.point(b.x - dx * 0.26, b.y - dy * 0.26);
                let along = at - tail;
                let side = vec2(-along.y, along.x).normalize_or_zero() * r * 0.55;
                let (bright, none) = (with_alpha(c, 0.75 * k), with_alpha(c, 0.0));
                let q = [at + side, at - side, tail, tail].map(|v| (v.x, v.y));
                Pen::new(Vec2::ZERO, 1.0, 0.0).shaded(q, [bright, bright, none, none]);
                let twinkle = if k < 0.45 { 0.65 + 0.35 * (b.t * 12.0 + b.life * 90.0).sin() } else { 1.0 };
                art().shine(at, r * 3.0, with_alpha(c, 0.8 * k * twinkle));
                art().shine(at, r * 1.2, with_alpha(WHITE, k * twinkle));
            }
            Speck::Spark => {
                let a = (b.t * 3.0).clamp(0.0, 1.0);
                art().shine(at, r * 3.2, with_alpha(rgb(0xff9a3c), 0.8 * a));
                p.disc(b.x, b.y, b.r * 0.42 * a, rgb(0xfff2c4));
            }
            Speck::Water => {
                let a = (b.t * 2.0).clamp(0.0, 1.0);
                // A drop, drawn out along its way, in a little mist.
                let (dx, dy) = b.speed();
                let long = (dx.hypot(dy) * 0.030).min(0.34);
                let way = dy.atan2(dx);
                p.ellipse(b.x, b.y, b.r * 0.30 + long, b.r * 0.30, way, with_alpha(rgb(0xf0fafc), 0.85 * a));
                let k = 1.0 + 1.5 * (b.life - b.t);
                art().puff(at, r * 2.6 * k, r * 2.2 * k, with_alpha(rgb(0xe9f8fb), 0.38 * a));
            }
        }
    }
}

/// The cargo and the crate on the crane.
fn draw_load(p: &Pen, play: &Play, preview: bool, tint: Color) {
    let g = &play.game;
    let load = mix_color(tint, WHITE, 0.55);
    match &play.stow {
        Some(s) => match s.settling() {
            Some(t) => {
                let left = 1.0 - t * t * (3.0 - 2.0 * t);
                draw_hold(p, &g.hold, load, |_, y| ((s.row_before(y) - y as f32) * left, 1.0));
            }
            None => {
                draw_hold(p, &s.before, load, |x, y| {
                    let gone = s.gone(x, y);
                    (-0.35 * (gone * PI).sin() + gone * gone * 0.5, 1.0 - gone * gone)
                });
                // A light runs along the row as it goes.
                for &y in &s.rows {
                    for x in 0..W {
                        let gone = s.gone(x, y);
                        if gone > 0.0 && gone < 1.0 {
                            let at = p.point(x as f32 + 0.5, y as f32 + 0.5);
                            art().shine(at, p.scale * 1.5, with_alpha(rgb(0xffd978), 0.8 * (gone * PI).sin()));
                        }
                    }
                }
            }
        },
        None if !play.loose.is_empty() => {
            for l in play.loose.iter().filter(|l| !l.wet) {
                let pen = p.inner(l.x, l.y, 1.0, l.a).moved(-l.mid.0, -l.mid.1);
                cast_crate(&pen.moved(0.1, 0.14), &l.cells, 0.35);
                draw_crate(&pen, &l.cells, l.good, load);
            }
        }
        None => draw_hold(p, &g.hold, load, |_, _| (0.0, 1.0)),
    }
    if play.since < 0.35 && play.stow.is_none() {
        // A gleam on the crate that has just landed.
        let a = 0.42 * (1.0 - play.since / 0.35).powi(2);
        for &(x, y) in play.landed.iter().filter(|c| c.1 >= 0) {
            art().shine(p.point(x as f32 + 0.5, y as f32 + 0.5), p.scale * 1.1, with_alpha(LAMP, a));
        }
    }
    if g.over == Some(Over::Full) {
        // The crate that didn't fit sticks out of the top.
        draw_crate(&p.moved(g.now.x as f32, g.now.y as f32), &g.now.cells, g.now.good, load);
    }
    if g.over.is_none() && play.stow.is_none() && !play.idle {
        if play.fall.is_none() && preview {
            draw_landing(p, play);
        }
        draw_crane(p, play, tint, load);
    }
}

/// Waves breaking on her sides in a storm.
fn spray(v: &View, y: f32, t: f32) {
    let s = v.unit;
    for side in [-1.0f32, 1.0] {
        let beat = t * 0.42 + if side > 0.0 { 0.5 } else { 0.0 };
        let (n, k) = (beat.floor(), beat.fract());
        if k > 0.62 {
            continue;
        }
        let k = k / 0.62;
        let foot = vec2(v.centre + side * 7.0 * s, y);
        let thin = (1.0 - k).powf(1.3);
        for i in 0..26 {
            let own = |m: f32| ((i as f32 * 12.989 + n * 78.23 + m * 37.7).sin() * 4375.85).rem_euclid(1.0);
            let (out, up) = (side * (0.3 + 2.8 * own(0.618)), 1.2 + 3.6 * own(0.754));
            let p = foot + vec2(out * k * 1.6 + (own(0.2) - 0.5) * 1.5, -(up * k * 2.6 - 4.6 * k * k)) * s;
            if p.y > y + 0.2 * s {
                continue;
            }
            let r = s * (0.16 + 0.55 * k * own(0.41));
            art().puff(p, r * 1.5, r * 1.3, with_alpha(rgb(0xdceaf2), 0.50 * thin));
            disc(p.x, p.y, s * (0.02 + 0.035 * own(0.9)), with_alpha(WHITE, 0.6 * thin));
        }
    }
}

/// Strings of little flags under the beam, for a while after she reaches a port.
fn draw_bunting(p: &Pen, since: f32, t: f32, tint: Color) {
    let out = smoothstep(0.1, 0.9, since) * (1.0 - smoothstep(15.0, 16.0, since));
    if out <= 0.0 {
        return;
    }
    let colours = [rgb(0xffd84d), rgb(0xff5a36), rgb(0xfff3e6), rgb(0x3fbf8a), rgb(0x5cc4e8)];
    let (from, to) = (-0.25, W as f32 + 0.25);
    let swags = 3;
    let wide = (to - from) / swags as f32;
    let n = 7;
    // The string hangs in a curve from hook to hook, and sways a little.
    let at = |s: i32, k: f32| {
        let sway = (t * 1.6 + s as f32 * 1.3 + k * 3.0).sin() * 0.05;
        (from + wide * (s as f32 + k), -4.52 + (4.0 * k * (1.0 - k) * (0.62 + sway)) * out)
    };
    for s in 0..swags {
        for i in 0..n {
            let (a, b) = (at(s, i as f32 / n as f32), at(s, (i + 1) as f32 / n as f32));
            p.line(a.0, a.1, b.0, b.1, 0.045, multiply(rgb(0x4a3a30), tint));
            let c = multiply(colours[(s * n + i) as usize % colours.len()], tint);
            let flap = (t * 3.1 + (s * n + i) as f32 * 1.7).sin();
            let mid = ((a.0 + b.0) / 2.0 + 0.07 * flap, (a.1 + b.1) / 2.0 + 0.62 * out);
            let edge = |k: f32| (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
            p.triangle([edge(0.08), edge(0.92), mid], c);
            // One half in shade, as if folded.
            p.triangle([edge(0.5), edge(0.92), mid], darker(c, 0.86 + 0.08 * flap));
        }
    }
}

/// The cat on the rail. If she capsizes, it climbs to whatever is highest.
fn draw_mate(ship: &Pen, play: &Play, motion: bool, angle: f32, tint: Color) {
    let size = 1.25;
    let rail = ship.point(-1.18, 1.84);
    let mut at = rail;
    let mut turn = angle * 0.5;
    if play.sinking > 0.0 {
        let mid = W as f32 / 2.0;
        let top = if motion {
            let sides = hull_outline(Paint::Red).into_iter().filter(|o| o.0 < FLOOR + 1.6);
            sides
                .flat_map(|(y, half, _)| [ship.point(mid - half, y), ship.point(mid + half, y)])
                .min_by(|a, b| a.y.total_cmp(&b.y))
                .unwrap_or(rail)
        } else {
            ship.point(1.0, -5.0)
        };
        let k = smoothstep(0.35, 1.1, play.sinking);
        at = rail.lerp(top, k) - vec2(0.0, (k * PI).sin() * 2.0 * ship.scale);
        turn *= 1.0 - k;
    } else if let (true, Some(c)) = (motion, play.cheers.iter().rfind(|c| c.big && c.t < 0.9)) {
        // Two hops for joy.
        at.y -= (c.t / 0.45 * PI).sin().abs() * 0.45 * ship.scale;
    }
    let mood = if play.sinking >= 3.0 {
        Mood::Watching
    } else if play.sinking > 0.0 || play.fright > 0.0 {
        Mood::Alarmed
    } else if play.level > 14.0 && play.cheers.is_empty() {
        Mood::Asleep
    } else {
        Mood::at(play.needle)
    };
    let pen = Pen::new(at, size * ship.scale, turn);
    draw_cat(&pen, mood, play.sea_t, tint);
    if mood == Mood::Asleep && motion {
        draw_snores(&pen, play.sea_t);
    }
}

pub fn draw_scene(v: &View, play: &Play, motion: bool, preview: bool, quality: Quality) {
    let storm = play.game.mode == Mode::Storm;
    let (s, sea, t) = (v.unit, v.sea(), play.sea_t);
    let deep = play.deep();
    let light = Light::at(play.day, storm);
    let flash = if storm && motion { lightning(t).0 } else { 0.0 };
    let (sw, sh) = (screen_width(), screen_height());
    let back = Backdrop {
        sky: Area { x: 0.0, y: v.ship.y, w: sw, h: sea - v.ship.y },
        bottom: sh,
        s,
        t,
        light,
        storm,
        flash,
        quality,
        day: play.day,
        place: 0,
        dx: 0.0,
    };
    back.draw();
    back.swimmers();

    // Without motion she stays upright, and simply goes down if she capsizes.
    let drop = deep * if motion { 1.3 } else { SEA };
    let angle = if motion { play.sway * TILT } else { 0.0 };
    let ship =
        Pen::new(vec2(v.centre, v.top + s * (PIVOT + drop + play.dip)), s, angle).moved(-(W as f32) / 2.0, -PIVOT);
    let tint = mix_color(light.ship, WHITE, flash * 0.5);
    if deep == 0.0 {
        let lamps = [-1.5, W as f32 + 1.5].map(|x| ship.point(x, -3.7) + vec2(x.signum() * 1.3 * s, 0.0));
        back.lamplight(&lamps, sea + s * 0.4);
    }
    // Her shadow on the water behind her.
    let under = vec2(v.centre, sea + s * (NEAR - 0.05));
    art().puff(under, s * 11.0, s * 2.6, with_alpha(BLACK, 0.45 * (1.0 - deep)));
    draw_ship(&ship, Dress { tint, lamps: light.lamps, angle, t, paint: v.paint });
    draw_bunting(&ship, play.in_port, t, tint);
    draw_mate(&ship, play, motion, angle, tint);
    draw_load(&ship, play, preview, tint);
    draw_bits(&ship, play, false);
    if let Some(f) = &play.flung {
        let (w, h) = middle(&f.cells);
        draw_crate(&v.level().inner(f.x, f.y, 1.0, f.a).moved(-w, -h), &f.cells, f.good, tint);
    }
    // Tea and timber float; iron doesn't.
    for l in play.loose.iter().filter(|l| l.wet && l.good != Good::Iron) {
        let own = l.mid.0 * 1.7 + l.mid.1;
        let up = 0.9 * (1.0 - (-l.y * 1.6).exp()) - 0.55;
        let y = water_line(deep) - up + (t * 2.4 + own).sin() * 0.10;
        let pen = v.level().inner(l.x, y, 1.0, l.a + (t * 1.9 + own).sin() * 0.07).moved(-l.mid.0, -l.mid.1);
        draw_crate(&pen, &l.cells, l.good, tint);
    }
    // The near water hides only the bottom of the hull, so that the cargo stays in view.
    let rough = if storm { 0.24 } else { 0.10 };
    back.swell(sea + s * (NEAR - deep * 6.0), rough, 1.75, 1.3, 0.62, 1.0);
    if storm && motion && deep == 0.0 {
        spray(v, sea + s * NEAR, t);
    }
    draw_bits(&v.level(), play, true);
    back.swell(sea + s * (NEAR + 1.15 - deep * 6.0), rough * 0.9, 1.35, -1.1, 0.88, 0.72);
    if motion {
        back.air();
    }
    // Red closes in slowly from the edges while she is in danger. It doesn't pulse.
    let listing = if play.game.crates_to_right_her().is_some() { 0.5 } else { 0.0 };
    let danger = (play.danger / 3.0).max(listing).clamp(0.0, 1.0) * if play.game.over.is_none() { 1.0 } else { 0.0 };
    if danger > 0.0 {
        let red = |a: f32| with_alpha(rgb(0xd0200c), a * danger);
        let flat = Pen::new(vec2(0.0, v.ship.y), 1.0, 0.0);
        let (wide, h) = (s * 3.2, sh - v.ship.y);
        // On the right it carries on behind the column, to the edge of the window.
        for (edge, inner) in [(0.0, wide), (sw, v.ship.w.min(sw - wide) - wide * 0.4)] {
            let half = edge + (inner - edge) * 0.5;
            flat.shaded([(edge, 0.0), (half, 0.0), (half, h), (edge, h)], [red(0.62), red(0.22), red(0.22), red(0.62)]);
            flat.shaded([(half, 0.0), (inner, 0.0), (inner, h), (half, h)], [red(0.22), red(0.0), red(0.0), red(0.22)]);
        }
    }
    if storm && motion {
        drops(Area { x: 0.0, y: sea + s * (NEAR + 0.35), w: sw, h: sh - sea - s * (NEAR + 0.35) }, t, s);
        rain(Area { x: 0.0, y: v.ship.y, w: sw, h: sh - v.ship.y }, t, v.u);
    }
    if flash > 0.0 {
        draw_rectangle(0.0, v.ship.y, sw, sh, with_alpha(rgb(0xc8d4ff), 0.05 * flash));
    }
}

/// Points and good news, rising from the hold.
pub fn draw_cheers(ui: &Ui, v: &View, play: &Play) {
    for c in &play.cheers {
        let at = v.level().point(c.x, c.y);
        let k = c.t / CHEER;
        // It pops up a little larger, then stays, then fades.
        let pop = 1.0 + 0.35 * (1.0 - (c.t / 0.18).min(1.0)).powi(2);
        let a = ((1.0 - k) * 3.0).min(1.0) * (c.t / 0.08).min(1.0);
        // In steps, so that few sizes of letters have to be made.
        let size = (v.unit * if c.big { 1.9 } else { 1.05 } * pop / 4.0).round() * 4.0;
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (0.7, 0.7), (-0.7, 0.7), (0.0, 2.2)] {
            let o = size * 0.05;
            ui.title(&c.text, at.x + dx * o, at.y + dy * o, size, with_alpha(rgb(0x2a1604), a * a));
        }
        ui.title(&c.text, at.x, at.y, size, with_alpha(if c.big { HIGHLIGHT } else { rgb(0xfff3c4) }, a));
    }
}

// ----- The gauge ---------------------------------------------------------------------

/// The scale runs a little past 1, so that the red starts exactly where the danger does.
const GAUGE_END: f32 = 1.32;

pub fn draw_gauge(ui: &Ui, v: &View, play: &Play, preview: bool) {
    let u = ui.u;
    let w = (v.ship.w - 24.0 * u).min(760.0 * u);
    let w = if v.tall { v.column.w } else { w };
    let a = Area { x: v.centre - w / 2.0, y: v.ship.y + if v.tall { 6.0 } else { 10.0 } * u, w, h: 54.0 * u };
    plate(&a, 11.0 * u, u, INK);
    let size = 16.0 * u;
    ui.text_mid(&play.tilt_text(), a.x + 14.0 * u, a.y + 15.0 * u, size, TEXT_LIGHT);
    ui.text_right(&play.warning_text(), a.x + a.w - 14.0 * u, a.y + 15.0 * u, size, rgb(0xffb199));

    let bar = Area { x: a.x + 13.0 * u, y: a.y + 29.0 * u, w: a.w - 26.0 * u, h: 15.0 * u };
    draw_scale(&bar, u, play.needle, (preview && !play.busy()).then_some(play.marker));
}

/// Where a lean is on the gauge's scale.
pub fn on_scale(bar: &Area, lean: f32) -> f32 {
    bar.x + bar.w * (0.5 + 0.5 * lean.clamp(-1.28, 1.28) / GAUGE_END)
}

/// The scale of the gauge with its needle, and the dashed marker if there is one.
pub fn draw_scale(bar: &Area, u: f32, needle: f32, marker: Option<f32>) {
    let at = |lean: f32| on_scale(bar, lean);
    let (red, amber) = (rgb(0xd8321c), rgb(0xf7b04a));
    groove(&bar.grown(2.0 * u), 9.0 * u, u, rgb(0x031a22));
    // Enamel: lit from above, like a tube.
    let shades = |c: Color| (darker(mix_color(c, WHITE, 0.28), 1.0), darker(c, 0.74));
    let (top, bottom) = shades(red);
    gradient_rect(bar, 7.5 * u, top, bottom);
    for (zone, color) in [(1.0, amber), (0.65, rgb(0x237a90)), (0.2, rgb(0x5cdca4))] {
        let (top, bottom) = shades(color);
        gradient_rect(&Area { x: at(-zone), w: at(zone) - at(-zone), ..*bar }, 0.0, top, bottom);
    }
    // The red is hatched as well, for anyone who can't tell it from the others by colour.
    for (from, to) in [(bar.x + 7.0 * u, at(-1.0)), (at(1.0), bar.x + bar.w - 7.0 * u)] {
        let (lean, wide, step) = (5.0 * u, 3.0 * u, 11.0 * u);
        let n = ((to - from - lean - wide) / step).floor().max(0.0);
        let first = from + (to - from - lean - wide - n * step) / 2.0;
        for i in 0..=n as i32 {
            let x = first + i as f32 * step;
            let (top, bottom) = (bar.y + 1.0 * u, bar.y + bar.h - 1.0 * u);
            let c = with_alpha(rgb(0xffd9cc), 0.55);
            draw_triangle(vec2(x + lean, top), vec2(x + lean + wide, top), vec2(x, bottom), c);
            draw_triangle(vec2(x + lean + wide, top), vec2(x + wide, bottom), vec2(x, bottom), c);
        }
    }
    // Where she is now shines, and a line marks each zone and the middle.
    let here = match needle.abs() {
        n if n <= 0.2 => rgb(0x7dffc4),
        n if n <= 0.65 => rgb(0x8fe6ff),
        n if n <= 1.0 => rgb(0xffd98a),
        _ => rgb(0xff9a80),
    };
    art().shine(vec2(at(needle), bar.centre().y), 34.0 * u, with_alpha(here, 0.55));
    for z in [-1.0, -0.65, -0.2, 0.2, 0.65, 1.0] {
        draw_rectangle(at(z) - 0.75 * u, bar.y, 1.5 * u, bar.h, with_alpha(rgb(0x031a22), 0.55));
    }
    draw_rectangle(at(0.0) - u, bar.y + bar.h * 0.55, 2.0 * u, bar.h * 0.45, with_alpha(WHITE, 0.75));
    let gloss = Area { x: bar.x + 5.0 * u, y: bar.y + 1.5 * u, w: bar.w - 10.0 * u, h: 4.0 * u };
    gradient_rect(&gloss, 2.0 * u, with_alpha(WHITE, 0.38), with_alpha(WHITE, 0.08));

    let post = |x: f32, w: f32| Area { x: x - w / 2.0, y: bar.y - 4.0 * u, w, h: bar.h + 8.0 * u };
    if let Some(marker) = marker {
        let m = post(at(marker), 12.0 * u);
        // Dashed: gaps are left in each side. Dark under it, so that it shows on any colour.
        let dash = m.h / 5.0;
        for (o, color) in [(1.0, with_alpha(BLACK, 0.5)), (0.0, WHITE)] {
            let o = o * u;
            for i in [0.0, 2.0, 4.0] {
                for x in [m.x, m.x + m.w - 2.0 * u] {
                    draw_rectangle(x + o, m.y + i * dash + o, 2.0 * u, dash, color);
                }
            }
            for y in [m.y, m.y + m.h - 2.0 * u] {
                draw_rectangle(m.x + o, y + o, m.w, 2.0 * u, color);
            }
        }
    }
    let n = post(at(needle), 6.0 * u);
    gradient_rect(&n.grown(2.0 * u), 5.0 * u, rgb(0x031a22), rgb(0x031a22));
    gradient_rect(&n, 3.0 * u, WHITE, rgb(0xcfdcdf));
}

// ----- The column at the right -------------------------------------------------------

/// Where the "Throw overboard" button is.
pub fn throw_button(v: &View) -> Area {
    let c = v.column;
    if v.tall {
        let w = (c.w * 0.27).min(130.0 * v.u);
        return Area { x: c.x + c.w - w, w, ..c };
    }
    Area { x: c.x, y: c.y + 388.0 * v.u, w: c.w, h: 52.0 * v.u }
}

pub struct Column<'a> {
    pub best: u32,
    pub mouse: Vec2,
    /// What to press, as (action, key).
    pub help: &'a [(&'a str, &'a str)],
}

pub fn draw_column(ui: &Ui, v: &View, play: &Play, col: Column) {
    if v.tall {
        return draw_row(ui, v, play, col);
    }
    let (u, c, g) = (ui.u, v.column, &play.game);
    // Score, rows and best.
    plate(&Area { h: 104.0 * u, ..c }, 11.0 * u, u, INK);
    let row = |y: f32, name: &str, value: u32, size: f32, color: Color| {
        let y = c.y + y * u;
        ui.text_mid(name, c.x + 12.0 * u, y, 14.0 * u, TEXT_SOFT);
        ui.text_right(&thousands(value), c.x + c.w - 12.0 * u, y, size * u, color);
    };
    row(23.0, "Points", g.score, 22.0, TEXT_LIGHT);
    row(54.0, "Rows", g.rows, 17.0, TEXT_LIGHT);
    row(81.0, "Best", col.best.max(g.score), 17.0, if g.score > col.best { HIGHLIGHT } else { TEXT_LIGHT });
    // The next crates.
    let quay = Area { x: c.x, y: c.y + 114.0 * u, w: c.w, h: 264.0 * u };
    plate(&quay, 11.0 * u, u, INK);
    // The next one stands in a little light.
    let spot = Area { x: quay.x + 9.0 * u, y: quay.y + 34.0 * u, w: quay.w - 18.0 * u, h: 76.0 * u };
    groove(&spot, 8.0 * u, u, rgb(0x0b4252));
    art().shine(spot.centre(), 62.0 * u, with_alpha(LAMP, 0.16));
    ui.text_fit("Next on the quay", &Area { h: 34.0 * u, ..quay }, 14.0 * u, TEXT_SOFT);
    for (i, w) in play.queue().iter().enumerate() {
        let size = if i == 0 { 26.0 } else { 21.0 } * u;
        // They wait on the boards of the quay, one stack behind the other.
        let boards = quay.y + [106.0, 180.0, 250.0][i.min(2)] * u;
        let pen = Pen::new(vec2(quay.x, boards), u, 0.0);
        let (from, to) = if i == 0 { (9.0, 126.0) } else { (22.0, 113.0) };
        let long = (to - from) / 135.0 * quay.w / u;
        let left = from / 135.0 * quay.w / u;
        let dim = 1.0 - 0.16 * i as f32;
        pen.planks(
            Area { x: left, y: 0.0, w: long, h: 6.0 },
            6.0,
            false,
            darker(WOOD, 1.15 * dim),
            darker(WOOD, 0.7 * dim),
        );
        let cells = w.shape.cells();
        // The tallest are drawn a little smaller, to stay clear of what's above them.
        let size = size.min(if i == 0 { 66.0 } else { 58.0 } * u / (2.0 * middle(&cells).1));
        draw_crate_at(vec2(quay.x + quay.w / 2.0, boards - middle(&cells).1 * size), size, &cells, w.good);
    }
    let b = throw_button(v);
    draw_throw(ui, &b, play, col.mouse);
    // What to press, if there's room.
    let line = 21.0 * u;
    let top = b.y + b.h + 10.0 * u;
    let height = line * col.help.len() as f32 + 16.0 * u;
    if !col.help.is_empty() && top + height <= c.y + c.h {
        plate(&Area { y: top, h: height, ..c }, 11.0 * u, u, INK);
        for (i, (what, key)) in col.help.iter().enumerate() {
            let y = top + 8.0 * u + line * (i as f32 + 0.5);
            ui.text_mid(what, c.x + 12.0 * u, y, 13.0 * u, TEXT_SOFT);
            ui.text_right(key, c.x + c.w - 12.0 * u, y, 13.0 * u, TEXT_LIGHT);
        }
    }
}

/// The same on a phone, in a row: points, the next crates, and overboard.
fn draw_row(ui: &Ui, v: &View, play: &Play, col: Column) {
    let (u, c, g) = (ui.u, v.column, &play.game);
    let (b, gap) = (throw_button(v), 6.0 * u);
    let points = Area { w: b.w * 1.18, ..c };
    plate(&points, 11.0 * u, u, INK);
    let row = |y: f32, name: &str, value: u32, size: f32, color: Color| {
        let y = c.y + y * u;
        ui.text_mid(name, points.x + 9.0 * u, y, 12.0 * u, TEXT_SOFT);
        ui.text_right(&thousands(value), points.x + points.w - 9.0 * u, y, size * u, color);
    };
    row(17.0, "Points", g.score, 16.0, TEXT_LIGHT);
    row(37.0, "Rows", g.rows, 14.0, TEXT_LIGHT);
    row(56.0, "Best", col.best.max(g.score), 14.0, if g.score > col.best { HIGHLIGHT } else { TEXT_LIGHT });
    let x = points.x + points.w + gap;
    let quay = Area { x, w: b.x - gap - x, ..c };
    plate(&quay, 11.0 * u, u, INK);
    // The next one, on the left, stands in a little light.
    let spot = Area { x: x + 5.0 * u, y: c.y + 5.0 * u, w: quay.w * 0.40, h: c.h - 10.0 * u };
    groove(&spot, 8.0 * u, u, rgb(0x0b4252));
    art().shine(spot.centre(), 30.0 * u, with_alpha(LAMP, 0.16));
    let rest = quay.x + quay.w - 4.0 * u - spot.x - spot.w;
    for (i, w) in play.queue().iter().take(3).enumerate() {
        let (at, wide) = match i {
            0 => (spot.x + spot.w / 2.0, spot.w - 10.0 * u),
            i => (spot.x + spot.w + rest * (0.25 + 0.5 * (i - 1) as f32), rest * 0.5 - 6.0 * u),
        };
        let cells = w.shape.cells();
        let (half_w, half_h) = middle(&cells);
        let size = if i == 0 { 16.0 } else { 12.5 } * u;
        let size = size.min(wide / (2.0 * half_w)).min((c.h - 18.0 * u) / (2.0 * half_h));
        draw_crate_at(vec2(at, c.y + c.h / 2.0), size, &cells, w.good);
    }
    draw_throw(ui, &b, play, col.mouse);
}

/// The buttons for the fingers. `held` are the ones being pressed.
pub fn draw_buttons(ui: &Ui, v: &View, held: impl Fn(Act) -> bool) {
    let u = ui.u;
    for (act, a) in &v.buttons {
        let color = if held(*act) { BUTTON_HOVER } else { BUTTON };
        key(a, 13.0 * u, u, with_alpha(color, 0.92));
        let word = match act {
            Act::Down => "Lower",
            Act::Turn => "Turn",
            Act::Drop => "Let go",
            _ => "",
        };
        let lift = if word.is_empty() { 0.0 } else { 9.0 };
        let c = a.centre() - vec2(0.0, lift * u);
        let pen = Pen::new(c, 12.0 * u, 0.0);
        let ink = TEXT_LIGHT;
        match act {
            Act::Left => pen.triangle([(-1.0, 0.0), (0.7, -1.1), (0.7, 1.1)], ink),
            Act::Right => pen.triangle([(1.0, 0.0), (-0.7, -1.1), (-0.7, 1.1)], ink),
            Act::Down => pen.triangle([(0.0, 0.7), (-0.95, -0.6), (0.95, -0.6)], ink),
            Act::Drop => {
                // An arrow down to the floor.
                pen.rect(-0.22, -1.05, 0.44, 0.9, ink);
                pen.triangle([(0.0, 0.65), (-0.8, -0.25), (0.8, -0.25)], ink);
                pen.rect(-0.9, 0.80, 1.8, 0.24, ink);
            }
            _ => {
                // Round in the direction that the crate turns.
                let n = 20;
                let at = |i: i32, r: f32| {
                    let t = PI * (-1.25 + 1.45 * i as f32 / n as f32);
                    (r * t.cos(), r * t.sin())
                };
                for i in 0..n {
                    pen.quad([at(i, 0.62), at(i, 0.92), at(i + 1, 0.92), at(i + 1, 0.62)], ink);
                }
                pen.triangle([(0.18, 0.40), (1.18, 0.50), (0.52, 1.12)], ink);
            }
        }
        if !word.is_empty() {
            ui.text_fit(word, &Area { y: a.y + a.h / 2.0 + 8.0 * u, h: 20.0 * u, ..*a }, 13.0 * u, ink);
        }
    }
}

/// Overboard, with a lifebelt for each throw.
fn draw_throw(ui: &Ui, b: &Area, play: &Play, mouse: Vec2) {
    let (u, g) = (ui.u, &play.game);
    let can = g.overboard > 0 && g.over.is_none();
    let color = match (can, b.contains(mouse)) {
        (false, _) => rgb(0x6d4a42),
        (true, true) => CORAL_HOVER,
        (true, false) => CORAL,
    };
    key(b, 11.0 * u, u, color);
    let ink = if can { CORAL_INK } else { rgb(0xc9b0a9) };
    // On two lines where it's narrow.
    let narrow = b.w < 140.0 * u;
    if narrow {
        ui.text_fit("Throw", &Area { y: b.y + 5.0 * u, h: 20.0 * u, ..*b }, 15.0 * u, ink);
        ui.text_fit("overboard", &Area { y: b.y + 23.0 * u, h: 20.0 * u, ..*b }, 15.0 * u, ink);
    } else {
        ui.text_fit("Throw overboard", &Area { h: b.h * 0.62, ..*b }, 15.5 * u, ink);
    }
    let step = (b.w / 5.4).min(18.0 * u);
    for i in 0..mobe_keel::engine::MOST_THROWS {
        let x = b.x + b.w / 2.0 + (i as f32 - 2.0) * step;
        let y = b.y + b.h * if narrow { 0.78 } else { 0.72 };
        if i < g.overboard {
            lifebelt(vec2(x, y), 6.5 * u, can);
        } else {
            disc(x, y, 3.0 * u, with_alpha(ink, 0.25));
        }
    }
}

/// A white ring with four red bands.
fn lifebelt(at: Vec2, r: f32, bright: bool) {
    let dim = if bright { 1.0 } else { 0.6 };
    disc(at.x, at.y + r * 0.15, r * 1.08, with_alpha(BLACK, 0.35));
    let pen = Pen::new(at, r, 0.4);
    let n = 24;
    for i in 0..n {
        let at = |i: i32, r: f32| {
            let a = i as f32 / n as f32 * 2.0 * PI;
            (a.cos() * r, a.sin() * r)
        };
        let color = if i % 6 < 2 { rgb(0xc22a12) } else { rgb(0xfffaf0) };
        pen.quad([at(i, 0.45), at(i, 1.0), at(i + 1, 1.0), at(i + 1, 0.45)], darker(color, dim));
    }
}

/// 12345 as "12,345".
pub fn thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A small ship on her own, for the "How to play" page: her keel line at x, floating
/// with the water at y (low, so that the cargo can be seen).
pub fn draw_small_ship(at: Vec2, size: f32, angle: f32, load: &[(Cells, Good, i32, i32)], paint: Paint) {
    let pen = Pen::new(at, size, angle).moved(-(W as f32) / 2.0, -FLOOR - 1.2);
    draw_ship(&pen, Dress { tint: WHITE, lamps: 0.0, angle, t: 0.0, paint });
    for (cells, good, x, y) in load {
        draw_crate(&pen.moved(*x as f32, *y as f32), cells, *good, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_get_commas() {
        assert_eq!([0, 999, 1000, 1234567].map(thousands), ["0", "999", "1,000", "1,234,567"]);
    }

    #[test]
    fn the_hull_narrows_smoothly_to_the_keel() {
        let hull = hull_outline(Paint::Red);
        assert!(hull.windows(2).all(|w| w[1].0 > w[0].0 && w[1].1 <= w[0].1 + 1e-4));
        // The hold fits inside her.
        assert!(hull.iter().filter(|p| p.0 < BILGE).all(|p| p.1 > 6.35));
    }
}
