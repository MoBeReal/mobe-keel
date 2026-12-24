//! The picture: sky, sea, the ship seen from the end with her hold cut open, the cargo
//! and the crane; the gauge at the top and the column at the right. All of it is drawn
//! from simple shapes, in the colours of the web prototype.

use crate::play::{middle, Play, Speck};
use crate::ui::*;
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;
use mobe_keel::engine::{Cells, Good, Hold, Mode, Over, H, W};
use std::f32::consts::PI;

/// How far the ship tilts on screen for a lean of 1. More than this was sickening.
const TILT: f32 = 0.13;
/// The point she turns about, down from the top of the hold.
const PIVOT: f32 = 8.3;

const WOOD: Color = rgb(0x8a5a3c);
const ROPE: Color = rgb(0x5b3a29);
const HULL: Color = rgb(0xff5a36);
const HULL_LOW: Color = rgb(0xb93418);
const CREAM: Color = rgb(0xfff3e6);
const HOLD: Color = rgb(0x0d2d3a);
const HOLD_STRIPE: Color = rgb(0x143c4b);
const LAMP: Color = rgb(0xffe9a8);
const FLAG: Color = rgb(0xffd84d);

/// Where things are in the window.
pub struct View {
    /// The part of the window for the ship: under the header, left of the column.
    pub ship: Area,
    pub column: Area,
    /// Pixels for one square of the hold.
    unit: f32,
    /// The top of the hold's own coordinates: the middle of the hold across, y = 0.
    centre: f32,
    top: f32,
    /// The size of fixed things.
    u: f32,
}

impl View {
    pub fn new(ui: &Ui) -> View {
        let u = ui.u;
        let (sw, sh) = (screen_width(), screen_height());
        let column =
            Area { x: sw - 188.0 * u, y: ui.header_h + 12.0 * u, w: 176.0 * u, h: sh - ui.header_h - 24.0 * u };
        let ship = Area { x: 0.0, y: ui.header_h, w: column.x, h: sh - ui.header_h };
        let gauge = 66.0 * u;
        let unit = (ship.w / 18.0).min((ship.h - gauge) / 20.6);
        let spare = (ship.h - gauge - unit * 20.6).max(0.0);
        let top = ship.y + gauge + spare * 0.6 + unit * 6.0;
        View { ship, column, unit, centre: ship.x + ship.w / 2.0, top, u }
    }

    fn sea(&self) -> f32 {
        self.top + self.unit * 9.0
    }

    /// A pen in the hold's coordinates, for a ship that isn't leaning.
    fn level(&self) -> Pen {
        Pen::new(vec2(self.centre, self.top), self.unit, 0.0).moved(-(W as f32) / 2.0, 0.0)
    }
}

// ----- Crates --------------------------------------------------------------------

/// Main colour, dark and light, for tea, timber and iron.
const GOODS: [[Color; 3]; 3] = [
    [rgb(0xf2cf73), rgb(0xc99a35), rgb(0xfbe6a8)],
    [rgb(0xd9773c), rgb(0x9c4a1d), rgb(0xf0a06b)],
    [rgb(0x8ea4b8), rgb(0x516a80), rgb(0xc0d0dd)],
];

/// Which sides of a square join more of the same crate.
#[derive(Clone, Copy)]
struct Joins {
    left: bool,
    right: bool,
    up: bool,
    down: bool,
}

fn joins(has: impl Fn(i32, i32) -> bool, x: i32, y: i32) -> Joins {
    Joins { left: has(x - 1, y), right: has(x + 1, y), up: has(x, y - 1), down: has(x, y + 1) }
}

/// One square of a crate.
fn square(pen: &Pen, x: f32, y: f32, good: Good, j: Joins, size: f32) {
    let [main, dark, light] = GOODS[good.index()];
    let p = pen.inner(x + 0.5, y + 0.5, size, 0.0).moved(-0.5, -0.5);
    let i = 0.045;
    let l = if j.left { -0.01 } else { i };
    let r = if j.right { 1.01 } else { 1.0 - i };
    let t = if j.up { -0.01 } else { i };
    let b = if j.down { 1.01 } else { 1.0 - i };
    p.rect(l, t, r - l, b - t, main);
    match good {
        Good::Tea => {
            // A tea leaf.
            p.ellipse(0.5, 0.5, 0.24, 0.11, -0.7, dark);
            p.line(0.33, 0.65, 0.67, 0.35, 0.045, main);
        }
        Good::Timber => {
            // Planks, with knots.
            for k in [0.34, 0.67] {
                p.rect(l, k - 0.0225, r - l, 0.045, dark);
            }
            for (x, y, size) in [(0.3, 0.5, 0.085), (0.7, 0.17, 0.06), (0.62, 0.84, 0.06)] {
                p.disc(x, y, size, dark);
            }
        }
        Good::Iron => {
            // Rivets, and a bolt.
            for (x, y) in [(0.24, 0.24), (0.76, 0.24), (0.24, 0.76), (0.76, 0.76)] {
                p.disc(x, y, 0.075, dark);
            }
            p.rect(0.4, 0.4, 0.2, 0.2, dark);
        }
    }
    if !j.up {
        p.rect(l, t, r - l, 0.07, light);
    }
    if !j.down {
        p.rect(l, b - 0.08, r - l, 0.08, dark);
    }
    if !j.left {
        p.rect(l, t, 0.05, b - t, dark);
    }
    if !j.right {
        p.rect(r - 0.05, t, 0.05, b - t, dark);
    }
}

/// A whole crate, with its top left corner at the pen.
pub fn draw_crate(pen: &Pen, cells: &[(i32, i32)], good: Good) {
    for &(x, y) in cells {
        square(pen, x as f32, y as f32, good, joins(|a, b| cells.contains(&(a, b)), x, y), 1.0);
    }
}

/// A crate centred at a point on the screen.
pub fn draw_crate_at(at: Vec2, size: f32, cells: &[(i32, i32)], good: Good) {
    let (w, h) = middle(cells);
    draw_crate(&Pen::new(at, size, 0.0).moved(-w, -h), cells, good);
}

/// Everything in the hold. `place` gives each square a shift down and a size.
fn draw_hold(pen: &Pen, hold: &Hold, place: impl Fn(usize, usize) -> (f32, f32)) {
    for (y, row) in hold.iter().enumerate() {
        for (x, cargo) in row.iter().enumerate() {
            let Some(c) = cargo else { continue };
            let (down, size) = place(x, y);
            if size <= 0.0 {
                continue;
            }
            let same = |a: i32, b: i32| {
                (0..W as i32).contains(&a)
                    && (0..H as i32).contains(&b)
                    && hold[b as usize][a as usize].is_some_and(|o| o.id == c.id)
            };
            square(pen, x as f32, y as f32 + down, c.good, joins(same, x as i32, y as i32), size);
        }
    }
}

// ----- Sky and sea -----------------------------------------------------------------

fn draw_sky(a: Area, top: Color, bottom: Color) {
    let corner = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
    draw_mesh(&Mesh {
        vertices: vec![
            corner(a.x, a.y, top),
            corner(a.x + a.w, a.y, top),
            corner(a.x + a.w, a.y + a.h, bottom),
            corner(a.x, a.y + a.h, bottom),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    });
}

struct Wave {
    y: f32,
    height: f32,
    len: f32,
    speed: f32,
    color: Color,
}

/// Water from a wavy line down to the bottom of the window.
fn draw_water(w: Wave, t: f32, u: f32) {
    let (sw, sh) = (screen_width(), screen_height());
    let top = |x: f32| {
        let k = x / (w.len * u);
        w.y + ((k + t * w.speed).sin() + (k * 0.43 - t * w.speed * 0.6).sin() * 0.6) * w.height
    };
    let step = 8.0 * u;
    let mut x = 0.0;
    while x < sw {
        let next = x + step;
        let (a, b) = (vec2(x, top(x)), vec2(next, top(next)));
        draw_triangle(a, b, vec2(next, sh), w.color);
        draw_triangle(a, vec2(next, sh), vec2(x, sh), w.color);
        x = next;
    }
}

/// A hill, as a smooth hump.
fn draw_hill(from: f32, to: f32, base: f32, height: f32, color: Color) {
    let n = 40;
    let at = |i: i32| {
        let k = i as f32 / n as f32;
        vec2(mix(from, to, k), base - height * (4.0 * k * (1.0 - k)).powf(0.9))
    };
    for i in 0..n {
        let (a, b) = (at(i), at(i + 1));
        draw_triangle(a, b, vec2(b.x, base), color);
        draw_triangle(a, vec2(b.x, base), vec2(a.x, base), color);
    }
}

fn draw_calm_sky(v: &View, t: f32) {
    let (sw, sea, s, u) = (screen_width(), v.sea(), v.unit, v.u);
    let (y0, h) = (v.ship.y, v.ship.h);
    draw_sky(Area { x: 0.0, y: y0, w: sw, h: sea - y0 + s }, rgb(0x8fd6ec), rgb(0xe6f6ee));
    disc(v.ship.w * 0.88, y0 + h * 0.27, s * 1.3, rgb(0xffe28a));
    for (x, y, size) in [(0.10, 0.22, 1.2), (0.70, 0.15, 1.0)] {
        let wide = sw + 160.0 * u;
        let x = (x * sw + t * 4.0 * u).rem_euclid(wide) - 80.0 * u;
        for (a, b, r) in [(0.0, 0.0, 14.0), (16.0, -7.0, 18.0), (36.0, 0.0, 15.0), (18.0, 5.0, 16.0)] {
            let k = size * u;
            disc(x + a * k, y0 + y * h + b * k, r * k, rgb(0xf4fbfb));
        }
    }
    draw_hill(-sw * 0.02, sw * 0.27, sea + 6.0 * u, s * 2.4, rgb(0x7fb9a0));
    draw_hill(sw * 0.62, sw * 1.12, sea + 6.0 * u, s * 1.9, rgb(0x9ccdb4));
    // The lighthouse.
    let pen = Pen::new(vec2(sw * 0.07, sea - s * 1.7), s, 0.0);
    let half = |y: f32| 0.32 + 0.18 * (y + 3.0) / 3.0;
    let band = |from: f32, to: f32, c: Color| {
        pen.quad([(-half(from), from), (half(from), from), (half(to), to), (-half(to), to)], c);
    };
    band(-3.0, 0.4, WHITE);
    band(-2.1, -1.4, rgb(0xe8492a));
    band(-0.7, 0.0, rgb(0xe8492a));
    pen.rect(-0.22, -3.45, 0.44, 0.45, rgb(0xffe28a));
    pen.rect(-0.4, -3.05, 0.8, 0.12, rgb(0xe8492a));
    pen.triangle([(-0.36, -3.45), (0.36, -3.45), (0.0, -3.95)], rgb(0xe8492a));
}

fn draw_storm_sky(v: &View, t: f32, motion: bool) {
    let (sw, sh, sea, s, u) = (screen_width(), screen_height(), v.sea(), v.unit, v.u);
    let (y0, h) = (v.ship.y, v.ship.h);
    draw_sky(Area { x: 0.0, y: y0, w: sw, h: sea - y0 + s }, rgb(0x1a2440), rgb(0x4d6681));
    let flat = Pen::new(Vec2::ZERO, 1.0, 0.0);
    for i in 0..10 {
        let wide = sw + 8.0 * s;
        let x = (i as f32 * 0.137 * sw + t * 8.0 * u).rem_euclid(wide) - 4.0 * s;
        flat.ellipse(x, y0 + h * (0.08 + 0.07 * (i % 3) as f32), s * 3.6, s * 1.1, 0.0, rgb(0x2a3654));
    }
    if motion {
        // Faint rain.
        for i in 0..80 {
            let i = i as f32;
            let (x, y, k) = ((i * 0.618_034).fract(), (i * 0.754_877_7).fract(), i % 5.0);
            let x = (x * sw - t * 90.0 * u * (1.0 + k * 0.1)).rem_euclid(sw);
            let y = y0 + (y * h + t * 420.0 * u).rem_euclid(sh - y0);
            draw_line(x, y, x - 4.0 * u, y + 15.0 * u, 1.2 * u, Color::new(0.81, 0.89, 0.94, 0.19));
        }
    }
}

// ----- The ship --------------------------------------------------------------------

/// Half her width at each height, from the deck to the keel, with the paint below it.
fn hull_outline() -> Vec<(f32, f32, Color)> {
    let side = |y: f32| 7.7 - 0.4 * (y - 2.0) / 7.8;
    let mut out = vec![
        (2.0, side(2.0), CREAM),
        (2.45, side(2.45), HULL),
        (9.35, side(9.35), CREAM),
        (9.7, side(9.7), HULL_LOW),
        (9.8, side(9.8), HULL_LOW),
    ];
    let n = 24;
    for i in 1..=n {
        // The turn of the bilge: a curve from the side round to the bottom.
        let t = i as f32 / n as f32;
        let curve = |a: f32, b: f32, c: f32| (1.0 - t).powi(2) * a + 2.0 * t * (1.0 - t) * b + t * t * c;
        out.push((curve(9.8, 13.2, 13.5), curve(7.3, 7.0, 3.2), HULL_LOW));
    }
    out.extend([(13.7, 0.5, HULL_LOW), (14.7, 0.35, HULL_LOW)]);
    out
}

/// The ship seen from the end: the hold is a slice through her.
fn draw_ship(p: &Pen, t: f32) {
    let w = W as f32;
    // The crane's posts and beam, with two flags.
    for x in [-0.75, w + 0.25] {
        p.rect(x, -4.7, 0.5, 7.5, WOOD);
    }
    p.rect(-1.1, -5.0, w + 2.2, 0.45, WOOD);
    let f = (t * 2.0).sin() * 0.08;
    for x in [-0.5, w + 0.5] {
        p.triangle([(x, -6.2), (x + 1.3, -5.9 + f), (x, -5.55)], FLAG);
        p.rect(x - 0.06, -6.2, 0.12, 1.3, FLAG);
    }
    let mid = w / 2.0;
    for pair in hull_outline().windows(2) {
        let ((y0, h0, paint), (y1, h1, _)) = (pair[0], pair[1]);
        p.quad([(mid - h0, y0), (mid + h0, y0), (mid + h1, y1), (mid - h1, y1)], paint);
    }
    // The hold.
    p.rect(-0.35, -0.1, w + 0.7, 12.45, WOOD);
    p.rect(0.0, -0.1, w, 12.1, HOLD);
    for i in 0..W / 2 {
        p.rect(i as f32 * 2.0 + 1.0, -0.1, 1.0, 12.1, HOLD_STRIPE);
    }
    // The keel line, dashed.
    for i in 0..20 {
        p.rect(mid - 0.03, i as f32 * 0.6 + 0.1, 0.06, 0.3, with_alpha(FLAG, 0.4));
    }
}

/// Lamplight on the columns below the hanging crate, and lines where it would rest.
fn draw_landing(p: &Pen, play: &Play) {
    let now = &play.game.now;
    let rest = play.game.rest();
    let half = middle(&now.cells).1;
    for x in 0..W as i32 {
        let Some(low) = now.cells.iter().filter(|c| c.0 == x).map(|c| c.1 + 1).max() else { continue };
        let from = (play.y - half + low as f32).max(0.0);
        let to = (rest + low) as f32;
        let left = (now.x + x) as f32;
        if to > from {
            p.rect(left, from, 1.0, to - from, with_alpha(LAMP, 0.11));
        }
        if to > 0.0 {
            p.rect(left + 0.07, to - 0.105, 0.86, 0.09, LAMP);
        }
    }
}

fn draw_crane(p: &Pen, play: &Play) {
    let now = &play.game.now;
    let (w, h) = middle(&now.cells);
    let (x, y) = (play.x, play.y);
    if play.fall.is_none() {
        // The rope, and the sling round the crate.
        let hook = (y - h - 0.7).max(-4.5);
        p.line(x, -4.6, x, hook, 0.1, ROPE);
        for side in [-1.0, 1.0] {
            p.line(x, hook, x + side * w * 0.6, y - h + 0.1, 0.1, ROPE);
        }
    }
    p.rect(x - 0.6, -5.2, 1.2, 0.75, INK);
    draw_crate(&p.inner(x, y, 1.0, play.a).moved(-w, -h), &now.cells, now.good);
}

fn draw_bits(p: &Pen, play: &Play, water: bool) {
    for b in play.bits.iter().filter(|b| (b.kind == Speck::Water) == water) {
        let (color, fade) = match b.kind {
            Speck::Dust => (rgb(0xd8e6e8), 3.0),
            Speck::Gold => (LAMP, 3.0),
            Speck::Water => (rgb(0xe9f8fb), 2.0),
        };
        p.disc(b.x, b.y, b.r, with_alpha(color, (b.t * fade).clamp(0.0, 1.0)));
    }
}

/// The cargo and the crate on the crane.
fn draw_load(p: &Pen, play: &Play, preview: bool) {
    let g = &play.game;
    match &play.stow {
        Some(s) => match s.settling() {
            Some(t) => {
                let left = 1.0 - t * t * (3.0 - 2.0 * t);
                draw_hold(p, &g.hold, |_, y| ((s.row_before(y) - y as f32) * left, 1.0));
            }
            None => draw_hold(p, &s.before, |x, y| {
                let gone = s.gone(x, y);
                (-0.35 * (gone * PI).sin() + gone * gone * 0.5, 1.0 - gone * gone)
            }),
        },
        None => draw_hold(p, &g.hold, |_, _| (0.0, 1.0)),
    }
    if g.over == Some(Over::Full) {
        // The crate that didn't fit sticks out of the top.
        draw_crate(&p.moved(g.now.x as f32, g.now.y as f32), &g.now.cells, g.now.good);
    }
    if g.over.is_none() && play.stow.is_none() && !play.idle {
        if play.fall.is_none() && preview {
            draw_landing(p, play);
        }
        draw_crane(p, play);
    }
}

pub fn draw_scene(v: &View, play: &Play, motion: bool, preview: bool) {
    let storm = play.game.mode == Mode::Storm;
    let (s, sea, t) = (v.unit, v.sea(), play.sea_t);
    let deep = (play.sinking / 3.6).clamp(0.0, 1.0);
    let rough = s * if storm { 0.26 } else { 0.1 };
    if storm {
        draw_storm_sky(v, t, motion);
    } else {
        draw_calm_sky(v, t);
    }
    let water = |y: f32, height: f32, len: f32, speed: f32, color: Color| {
        draw_water(Wave { y, height, len, speed, color }, t, v.u);
    };
    water(sea, rough * 0.7, 70.0, 0.9, if storm { rgb(0x2c5066) } else { rgb(0x3aa0b4) });

    // Without motion she stays upright, and simply goes down if she capsizes.
    let drop = deep * if motion { 1.3 } else { 9.0 };
    let angle = if motion { play.sway * TILT } else { 0.0 };
    let ship = Pen::new(vec2(v.centre, v.top + s * (PIVOT + drop)), s, angle).moved(-(W as f32) / 2.0, -PIVOT);
    draw_ship(&ship, t);
    draw_load(&ship, play, preview);
    draw_bits(&ship, play, false);
    if let Some(f) = &play.flung {
        let (w, h) = middle(&f.cells);
        draw_crate(&v.level().inner(f.x, f.y, 1.0, f.a).moved(-w, -h), &f.cells, f.good);
    }
    // The near water hides only the bottom of the hull, so that the cargo stays in view.
    let near = if storm { rgb(0x16384b) } else { rgb(0x0b5a70) };
    water(sea + s * (4.05 - deep * 6.0), rough, 48.0, 1.3, with_alpha(near, 0.93));
    let nearest = if storm { rgb(0x0f2c3d) } else { rgb(0x084a5e) };
    water(sea + s * (5.1 - deep * 6.0), rough * 0.8, 36.0, -1.1, nearest);
    draw_bits(&v.level(), play, true);
}

// ----- The gauge ---------------------------------------------------------------------

/// The scale runs a little past 1, so that the red starts exactly where the danger does.
const GAUGE_END: f32 = 1.32;

pub fn draw_gauge(ui: &Ui, v: &View, play: &Play, preview: bool) {
    let u = ui.u;
    let w = (v.ship.w - 24.0 * u).min(760.0 * u);
    let a = Area { x: v.centre - w / 2.0, y: v.ship.y + 10.0 * u, w, h: 54.0 * u };
    rounded_rect(a.x, a.y, a.w, a.h, 10.0 * u, with_alpha(INK, 0.85));
    let size = 15.0 * u;
    ui.text_mid(&play.tilt_text(), a.x + 13.0 * u, a.y + 15.0 * u, size, TEXT_LIGHT);
    ui.text_right(&play.warning_text(), a.x + a.w - 13.0 * u, a.y + 15.0 * u, size, rgb(0xffb199));

    let bar = Area { x: a.x + 12.0 * u, y: a.y + 29.0 * u, w: a.w - 24.0 * u, h: 16.0 * u };
    let at = |lean: f32| bar.x + bar.w * (0.5 + 0.5 * lean.clamp(-1.28, 1.28) / GAUGE_END);
    let (red, amber) = (rgb(0xe23b24), rgb(0xf2a63b));
    rounded_rect(bar.x, bar.y, bar.w, bar.h, 8.0 * u, red);
    for (zone, color) in [(1.0, amber), (0.65, rgb(0x2b8ba0)), (0.2, rgb(0x3fbf8a))] {
        draw_rectangle(at(-zone), bar.y, at(zone) - at(-zone), bar.h, color);
    }
    let post = |x: f32, w: f32| Area { x: x - w / 2.0, y: bar.y - 4.0 * u, w, h: bar.h + 8.0 * u };
    if preview && !play.busy() {
        let m = post(at(play.marker), 12.0 * u);
        // Dashed: gaps are left in each side.
        let dash = m.h / 5.0;
        for i in [0.0, 2.0, 4.0] {
            for x in [m.x, m.x + m.w - 2.0 * u] {
                draw_rectangle(x, m.y + i * dash, 2.0 * u, dash, WHITE);
            }
        }
        for y in [m.y, m.y + m.h - 2.0 * u] {
            draw_rectangle(m.x, y, m.w, 2.0 * u, WHITE);
        }
    }
    let n = post(at(play.needle), 6.0 * u);
    let edge = n.grown(2.0 * u);
    rounded_rect(edge.x, edge.y, edge.w, edge.h, 5.0 * u, INK);
    rounded_rect(n.x, n.y, n.w, n.h, 3.0 * u, WHITE);
}

// ----- The column at the right -------------------------------------------------------

/// Where the "Throw overboard" button is.
pub fn throw_button(v: &View) -> Area {
    let c = v.column;
    Area { x: c.x, y: c.y + 388.0 * v.u, w: c.w, h: 52.0 * v.u }
}

pub struct Column<'a> {
    pub best: u32,
    pub mouse: Vec2,
    /// What to press, as (action, key).
    pub help: &'a [(&'a str, &'a str)],
}

pub fn draw_column(ui: &Ui, v: &View, play: &Play, col: Column) {
    let (u, c, g) = (ui.u, v.column, &play.game);
    let back = with_alpha(INK, 0.85);
    // Score, rows and best.
    rounded_rect(c.x, c.y, c.w, 104.0 * u, 10.0 * u, back);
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
    rounded_rect(quay.x, quay.y, quay.w, quay.h, 10.0 * u, back);
    ui.text_fit("Next on the quay", &Area { h: 34.0 * u, ..quay }, 14.0 * u, TEXT_SOFT);
    for (i, w) in play.queue().iter().enumerate() {
        let size = if i == 0 { 26.0 } else { 21.0 } * u;
        let y = quay.y + [72.0, 148.0, 218.0][i.min(2)] * u;
        draw_crate_at(vec2(quay.x + quay.w / 2.0, y), size, &w.shape.cells(), w.good);
    }
    // Overboard, with a lamp for each throw.
    let b = throw_button(v);
    let can = g.overboard > 0 && g.over.is_none();
    let color = match (can, b.contains(col.mouse)) {
        (false, _) => rgb(0x6d4a42),
        (true, true) => CORAL_HOVER,
        (true, false) => CORAL,
    };
    rounded_rect(b.x, b.y, b.w, b.h, 10.0 * u, color);
    let ink = if can { CORAL_INK } else { rgb(0xc9b0a9) };
    ui.text_fit("Throw overboard", &Area { h: b.h * 0.62, ..b }, 15.5 * u, ink);
    for i in 0..mobe_keel::engine::MOST_THROWS {
        let x = b.x + b.w / 2.0 + (i as f32 - 2.0) * 15.0 * u;
        let lit = i < g.overboard;
        disc(x, b.y + b.h * 0.74, 4.5 * u, if lit { ink } else { with_alpha(ink, 0.25) });
    }
    // What to press, if there's room.
    let line = 21.0 * u;
    let top = b.y + b.h + 10.0 * u;
    let height = line * col.help.len() as f32 + 16.0 * u;
    if top + height <= c.y + c.h {
        rounded_rect(c.x, top, c.w, height, 10.0 * u, back);
        for (i, (what, key)) in col.help.iter().enumerate() {
            let y = top + 8.0 * u + line * (i as f32 + 0.5);
            ui.text_mid(what, c.x + 12.0 * u, y, 13.0 * u, TEXT_SOFT);
            ui.text_right(key, c.x + c.w - 12.0 * u, y, 13.0 * u, TEXT_LIGHT);
        }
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
pub fn draw_small_ship(at: Vec2, size: f32, angle: f32, load: &[(Cells, Good, i32, i32)]) {
    let pen = Pen::new(at, size, angle).moved(-(W as f32) / 2.0, -13.2);
    draw_ship(&pen, 0.0);
    for (cells, good, x, y) in load {
        draw_crate(&pen.moved(*x as f32, *y as f32), cells, *good);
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
        let hull = hull_outline();
        assert!(hull.windows(2).all(|w| w[1].0 > w[0].0 && w[1].1 <= w[0].1 + 1e-4));
        // The hold fits inside her.
        assert!(hull.iter().filter(|p| p.0 < 9.8).all(|p| p.1 > 6.35));
    }
}
