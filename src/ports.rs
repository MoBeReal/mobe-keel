//! The coast at each port. There is one for each time of day, and between two of
//! them the coast slides by.

use crate::art::art;
use crate::play::PORTS;
use crate::scene::{smoothstep, Backdrop};
use crate::ui::*;
use macroquad::prelude::*;
use std::f32::consts::PI;

/// How far apart two ports are, in widths of the window.
const APART: f32 = 1.30;
/// How far the land runs out to sea past the edges of the window.
const SHORE: f32 = 0.13;

/// The ground at each port, by daylight.
const GROUND: [Color; PORTS] = [
    rgb(0x6fae8f), // home: firs and a lighthouse
    rgb(0x62b36a), // the palm island
    rgb(0x9cbf5e), // windmills
    rgb(0x96705f), // the domed city
    rgb(0x77806f), // the castle on the cliffs
    rgb(0xd5e6f2), // the ice
    rgb(0x555a76), // the city
    rgb(0x9a9a7c), // the red gate
    rgb(0x4f9a6a), // the falls
];

fn hump(x: f32, at: f32, wide: f32) -> f32 {
    (1.0 - ((x - at) / wide).powi(2)).max(0.0)
}

impl Backdrop {
    /// The coast for the time of day: one port, or two on the way from one to the next.
    pub fn ports(&self, day: f32) {
        let day = day.max(0.0);
        let (n, f) = (day.floor() as usize, day.fract());
        let f = f * f * (3.0 - 2.0 * f);
        for (place, along) in [(n, -f), (n + 1, 1.0 - f)] {
            if along.abs() < 1.0 {
                Backdrop { dx: along * APART * self.sky.w, place: place % PORTS, ..*self }.port();
            }
        }
    }

    /// The colour of land: near (0) or lost in the haze (1).
    fn haze(&self, t: f32) -> Color {
        let l = &self.light;
        mix_color(mix_color(l.land, multiply(GROUND[self.place], l.ship), 0.5), l.low, t)
    }

    /// Something's own colour in this light, as far off as `t` (0 to 1).
    fn tint(&self, c: u32, t: f32) -> Color {
        mix_color(multiply(rgb(c), self.light.ship), self.haze(0.3), t)
    }

    fn horizon(&self) -> f32 {
        self.sky.y + self.sky.h
    }

    /// A pen on the ground: x in widths of the window, up in squares, size in squares.
    fn on(&self, x: f32, up: f32, size: f32) -> Pen {
        Pen::new(vec2(self.dx + x * self.sky.w, self.horizon() - up * self.s), self.s * size, 0.0)
    }

    /// Land between two places (in widths of the window), as high as a function says, in
    /// squares. At the edges of the window it runs down into the sea just outside.
    fn ground(&self, from: f32, to: f32, height: &dyn Fn(f32) -> f32, top: Color, foot: Color) {
        let from = if from <= 0.0 { -SHORE } else { from };
        let to = if to >= 1.0 { 1.0 + SHORE } else { to };
        let shore = |x: f32| (((x + SHORE) / SHORE).min((1.0 + SHORE - x) / SHORE)).clamp(0.0, 1.0).powf(0.7);
        let pen = Pen::new(vec2(self.dx, self.horizon() + 1.0), 1.0, 0.0);
        let n = (130.0 * (to - from)) as i32 + 8;
        let at = |i: i32| {
            let x = mix(from, to, i as f32 / n as f32);
            (x * self.sky.w, -(height(x) * shore(x)).max(0.0) * self.s)
        };
        // The sun is at the right: slopes that face it are lighter, and the others are in shade.
        let side = |i: i32| {
            let ((x0, y0), (x1, y1)) = (at(i - 1), at(i + 1));
            1.0 + 0.20 * ((y1 - y0) / (x1 - x0) * 1.6).clamp(-1.0, 1.0)
        };
        let rim = mix_color(top, self.light.low, 0.45);
        for i in 0..n {
            let ((x0, y0), (x1, y1)) = (at(i), at(i + 1));
            if self.dx + x1 < 0.0 || self.dx + x0 > self.sky.w {
                continue;
            }
            // Halfway down, the light is that of a slope further along, so the land looks folded.
            let half = mix_color(top, foot, 0.5);
            let (a, b) = (darker(top, side(i)), darker(top, side(i + 1)));
            let fold = |i: i32| darker(half, 1.0 + 0.5 * (side(i - 4) - 1.0));
            let (c, d) = (fold(i), fold(i + 1));
            let (m0, m1) = (y0 * 0.55, y1 * 0.55);
            pen.shaded([(x0, y0), (x1, y1), (x1, m1), (x0, m0)], [a, b, d, c]);
            pen.shaded([(x0, m0), (x1, m1), (x1, 0.0), (x0, 0.0)], [c, d, foot, foot]);
            // Light along the top.
            let thin = 0.07 * self.s;
            if y0.min(y1) < -thin {
                let (bright, none) = (with_alpha(rim, 0.8), with_alpha(rim, 0.0));
                let q = [(x0, y0), (x1, y1), (x1, (y1 + thin).min(0.0)), (x0, (y0 + thin).min(0.0))];
                pen.shaded(q, [bright, bright, none, none]);
            }
        }
    }

    /// An uneven line, -1 to 1, along the coast.
    fn ridge(&self, x: f32, seed: f32, len: f32) -> f32 {
        let k = x * self.sky.w / (len * self.s) + seed;
        (k.sin() + 0.5 * (k * 2.13 + 1.0).sin() + 0.25 * (k * 4.7 + seed).sin() + 0.08 * (k * 13.0).sin()) / 1.8
    }

    /// Jagged peaks, 0 to 1.
    fn peaks(&self, x: f32, seed: f32, len: f32) -> f32 {
        let k = x * self.sky.w / (len * self.s) + seed;
        let saw = |k: f32| 1.0 - 2.0 * (k.fract() - 0.5).abs();
        0.62 * saw(k + 20.0) + 0.26 * saw(k * 2.37 + 20.3) + 0.12 * saw(k * 5.1 + 20.7)
    }

    /// How many of these are out of doors: none of them in a storm.
    fn out(&self, n: usize) -> usize {
        if self.storm {
            0
        } else {
            n
        }
    }

    fn port(&self) {
        match self.place {
            0 => self.home(),
            1 => self.palms(),
            2 => self.windmills(),
            3 => self.domes(),
            4 => self.castle(),
            5 => self.ice(),
            6 => self.city(),
            7 => self.gate(),
            _ => self.falls(),
        }
        self.vessel();
    }

    /// Every port has its own kind of ship, which crosses the bay along the horizon.
    fn vessel(&self) {
        let (s, l) = (self.s, &self.light);
        let size = [0.80, 0.80, 0.80, 0.85, 0.90, 0.80, 1.00, 0.85, 0.80][self.place];
        // From one edge of the window to the other, and round again.
        let wide = self.sky.w + 9.0 * s;
        let along = (self.t * 0.75 * s + (0.10 + 0.31 * self.place as f32) * wide).rem_euclid(wide);
        let rock = (self.t * 1.1).sin() * if self.storm { 0.07 } else { 0.015 };
        let p = Pen::new(vec2(self.dx + along - 4.5 * s, self.horizon() + 0.04 * s), s * size, rock);
        let c = |hex: u32| self.tint(hex, 0.16);
        let glass = |hex: u32| mix_color(c(hex), rgb(0xffdc8c), 0.95 * l.lamps);
        let hull = |from: f32, to: f32, deck: f32, bow: f32, color: Color| {
            // The bow, at the right, is higher than the stern and leans forward.
            p.quad([(from, -deck), (to, -bow), (to - 0.35, 0.12), (from + 0.18, 0.12)], color);
            p.quad(
                [(from + 0.12, -0.08), (to - 0.24, -0.08), (to - 0.35, 0.12), (from + 0.18, 0.12)],
                darker(color, 0.7),
            );
        };
        // Smoke drifts away behind.
        let smoke = |x: f32, y: f32| {
            for i in 0..6 {
                let k = (self.t * 0.35 + i as f32 / 6.0).fract();
                let r = s * size * (0.10 + 0.32 * k);
                let gray = with_alpha(self.tint(0xe8e8ec, 0.2), 0.50 * (1.0 - k));
                art().puff(p.point(x - 1.6 * k, y - 0.75 * k.sqrt()), r, r * 0.8, gray);
            }
        };
        // A sail filled by the wind: corners in order, darker towards the mast.
        let sail = |q: [(f32, f32); 4], color: Color| {
            p.shaded(q, [darker(color, 0.80), color, color, darker(color, 0.80)]);
        };
        match self.place {
            0 => {
                // A tug.
                hull(-1.05, 1.15, 0.34, 0.62, c(0x2f4a5c));
                p.rect(-1.0, -0.42, 1.9, 0.09, c(0xd8432c));
                p.rect(-0.25, -0.95, 0.75, 0.58, c(0xf7f1e4));
                p.rect(-0.05, -1.32, 0.48, 0.38, c(0xf7f1e4));
                p.rect(-0.12, -1.38, 0.62, 0.08, c(0xd8432c));
                p.rect(0.06, -1.24, 0.30, 0.18, glass(0x35566a));
                p.rect(-0.62, -1.25, 0.26, 0.88, c(0xd8432c));
                p.rect(-0.62, -1.25, 0.26, 0.16, c(0x2b3238));
                smoke(-0.5, -1.35);
            }
            1 => {
                // An outrigger with one bright sail.
                p.line(0.05, -0.1, 0.05, -1.5, 0.06, c(0x7a5534));
                // Shaped like the claw of a crab, with a pale band.
                let (foot, left, right) = ((0.30, -0.36), (-1.05, -1.60), (0.62, -2.10));
                let dip = (-0.12, -1.50);
                sail([foot, left, dip, right], c(0xff8a3c));
                let on = |a: (f32, f32), k: f32| (foot.0 + (a.0 - foot.0) * k, foot.1 + (a.1 - foot.1) * k);
                p.quad([on(left, 0.45), on(left, 0.68), on(dip, 0.68), on(dip, 0.45)], c(0xfff0d8));
                p.quad([on(dip, 0.45), on(dip, 0.68), on(right, 0.68), on(right, 0.45)], c(0xfff0d8));
                p.line(foot.0, foot.1, left.0, left.1, 0.05, c(0x7a5534));
                p.line(foot.0, foot.1, right.0, right.1, 0.05, c(0x7a5534));
                hull(-1.10, 1.25, 0.22, 0.42, c(0x8a4f2c));
                p.line(-0.75, 0.02, 0.85, 0.02, 0.09, c(0xc98a50));
            }
            2 => {
                // A flat barge full of flowers.
                hull(-1.75, 1.70, 0.30, 0.42, c(0x5b3a2c));
                for i in 0..9 {
                    let colour = [0xe8483a, 0xffc93c, 0xf07fa8][i % 3];
                    p.disc(-1.05 + 0.22 * i as f32, -0.36, 0.15, c(colour));
                }
                p.rect(-1.60, -0.78, 0.50, 0.50, c(0x3d7a68));
                p.rect(-1.66, -0.84, 0.62, 0.08, c(0xf3e4cf));
                p.rect(-1.46, -0.68, 0.20, 0.16, glass(0x4c6a7c));
                p.line(1.05, -0.3, 1.05, -2.0, 0.06, c(0x5b3a2c));
                sail([(1.00, -1.90), (1.00, -0.50), (-0.20, -0.62), (0.35, -1.62)], c(0xa8503a));
            }
            3 => {
                // A dhow with two slanting sails.
                for (x, high) in [(0.35, 2.3), (-0.75, 1.65)] {
                    p.line(x, -0.2, x + 0.12, -high * 0.78, 0.06, c(0x5e4030));
                    sail(
                        [(x + 0.70, -0.55), (x - 0.35, -high), (x - 0.60, -high * 0.62), (x - 0.62, -0.50)],
                        c(0xfbeed6),
                    );
                    p.line(x + 0.74, -0.50, x - 0.38, -high - 0.05, 0.05, c(0x5e4030));
                }
                hull(-1.35, 1.55, 0.48, 0.55, c(0x7a4630));
                p.rect(-1.32, -0.58, 0.62, 0.14, c(0xc89454));
            }
            4 => {
                // An old ship of the line, all sails set.
                for (x, high) in [(-0.85, 1.9), (0.0, 2.5), (0.85, 2.0)] {
                    p.rect(x - 0.03, -high, 0.06, high, c(0x4d382c));
                    for (from, to, wide) in [(0.30, 0.60, 0.44), (0.63, 0.92, 0.33)] {
                        let (a, b) = (-high * from, -high * to);
                        sail(
                            [(x - wide, a), (x - wide * 0.8, b), (x + wide * 0.8, b), (x + wide * 1.15, a)],
                            c(0xf6ecd8),
                        );
                    }
                    p.triangle([(x, -high - 0.16), (x, -high), (x - 0.34, -high - 0.08)], c(0xd8432c));
                }
                p.line(1.35, -0.55, 2.0, -0.95, 0.06, c(0x4d382c));
                hull(-1.55, 1.55, 0.72, 0.60, c(0x6b4430));
                p.rect(-1.45, -0.42, 2.80, 0.10, c(0xe8c069));
                for i in 0..7 {
                    p.rect(-1.18 + 0.36 * i as f32, -0.27, 0.13, 0.12, glass(0x2a2320));
                }
            }
            5 => {
                // A trawler, lit up.
                hull(-1.25, 1.30, 0.42, 0.75, c(0x2f6ea8));
                p.rect(0.10, -1.10, 0.62, 0.62, c(0xf2f4f6));
                p.rect(0.02, -1.18, 0.78, 0.09, c(0xe06a3a));
                p.rect(0.20, -0.98, 0.42, 0.18, glass(0x35566a));
                p.line(-0.55, -0.4, -0.55, -1.75, 0.06, c(0xe06a3a));
                p.line(-0.55, -1.70, -1.25, -0.95, 0.04, c(0xe06a3a));
                p.line(0.40, -1.15, 0.40, -1.65, 0.04, c(0xf2f4f6));
                self.gleam(p.point(-0.55, -1.75), 0.55, 0.8);
                self.gleam(p.point(0.40, -1.65), 0.40, 0.7);
            }
            6 => {
                // A white liner with rows of lit windows.
                hull(-2.30, 2.45, 0.50, 0.72, c(0x28335c));
                for (row, (from, to)) in [(-2.05, 1.65), (-1.80, 1.35), (-1.50, 1.00)].into_iter().enumerate() {
                    let y = -0.52 - 0.30 * row as f32;
                    p.rect(from, y - 0.28, to - from, 0.30, c(0xf4f2fa));
                    for i in 0..((to - from - 0.2) / 0.19) as i32 {
                        p.rect(from + 0.12 + 0.19 * i as f32, y - 0.19, 0.11, 0.11, glass(0x4c6a7c));
                    }
                }
                for x in [-0.95, -0.25] {
                    p.quad([(x, -1.98), (x + 0.34, -1.98), (x + 0.42, -1.38), (x, -1.38)], c(0xe8503c));
                    p.rect(x, -1.98, 0.34, 0.13, c(0x28335c));
                }
                smoke(-0.80, -2.05);
                self.gleam(p.point(-0.2, -0.8), 2.2, 0.30);
            }
            7 => {
                // A junk with ribbed red sails.
                for (x, high, wide) in [(0.45, 2.2, 0.62), (-0.65, 1.8, 0.50)] {
                    p.line(x, -0.2, x, -high - 0.1, 0.06, c(0x4a342a));
                    let edge = |k: f32| {
                        let y = -0.50 - (high - 0.50) * k;
                        [(x - wide * (1.0 - 0.25 * k), y), (x + wide * (0.75 - 0.35 * k * k), y - 0.10 * k)]
                    };
                    for i in 0..5 {
                        let ([a, b], [d, e]) = (edge(i as f32 / 5.0), edge((i + 1) as f32 / 5.0));
                        sail([a, b, e, d], c(if i % 2 == 0 { 0xd84a34 } else { 0xc43e2c }));
                        p.line(a.0, a.1, b.0, b.1, 0.035, c(0x5a2a20));
                    }
                }
                hull(-1.35, 1.30, 0.72, 0.55, c(0x6b4030));
                p.rect(-1.32, -0.92, 0.60, 0.24, c(0x9a5a3a));
                p.rect(-1.10, -0.86, 0.16, 0.12, glass(0x3a2a24));
            }
            _ => {
                // A long river boat with a rounded roof of reeds.
                hull(-1.70, 1.90, 0.20, 0.55, c(0x7a4a2e));
                p.quad([(1.45, -0.44), (1.90, -0.55), (2.08, -0.98), (1.88, -0.62)], c(0x7a4a2e));
                for x in [-0.95, -0.35, 0.25, 0.80] {
                    p.rect(x, -0.75, 0.06, 0.55, c(0x5a3824));
                }
                p.quad([(-1.15, -0.72), (1.05, -0.72), (0.85, -1.05), (-0.95, -1.05)], c(0xd2a860));
                p.quad([(-0.95, -1.05), (0.85, -1.05), (0.60, -1.18), (-0.70, -1.18)], c(0xe6c27c));
                for (i, x) in [-0.65, -0.05, 0.52].into_iter().enumerate() {
                    p.disc(x, -0.60, 0.11, c([0xe8483a, 0xffc93c, 0xe8483a][i]));
                    self.gleam(p.point(x, -0.60), 0.5, 0.7);
                }
            }
        }
        self.gleam(p.point(0.0, -0.5), 0.9, 0.22);
    }

    /// Hills on both sides, low where the ship is.
    fn hills(&self, high: f32, seed: f32) -> impl Fn(f32) -> f32 + '_ {
        move |x| {
            let k = ((x - 0.44).abs() / 0.44).clamp(0.0, 1.2).powf(1.6);
            k * (high + 0.25 * high * self.ridge(x, seed, 2.2)) - 0.12
        }
    }

    /// The near shore at the left.
    fn left_shore(&self, high: f32) -> impl Fn(f32) -> f32 {
        move |x| (1.0 - x / 0.21).clamp(0.0, 1.0).powf(0.55) * high - 0.05
    }

    fn far_mountains(&self, high: f32, seed: f32) {
        let far = |x: f32| high * (1.0 + 0.74 * self.ridge(x, seed, 2.6));
        self.ground(0.0, 1.0, &far, self.haze(0.72), self.haze(0.92));
    }

    // ----- The ports ----------------------------------------------------------

    fn home(&self) {
        self.far_mountains(1.55, 2.0);
        let mid = self.hills(2.0, 5.0);
        self.ground(0.0, 1.0, &mid, self.haze(0.38), self.haze(0.62));
        self.houses(&mid, 26, [0xfff1dc, 0xf6d9b8, 0xe9e4dc], [0xc8553d, 0xa8483a, 0x7a5a68], 0.0);
        self.church(self.on(0.755, mid(0.755).max(0.0) * 0.72, 0.95));
        for i in 0..20 {
            let k = |m: f32| (i as f32 * m + 0.47).fract();
            let x = if i % 4 == 0 { 0.19 + 0.09 * k(0.618) } else { 0.65 + 0.35 * k(0.618) };
            let up = mid(x).max(0.0) * (0.12 + 0.80 * k(0.754));
            let meadow = (0.78..0.87).contains(&x);
            if (x - 0.755).abs() * self.sky.w > 1.1 * self.s && !meadow {
                self.tree(self.on(x, up, 1.0), 0.15 + 0.10 * k(0.37), [0x3f8a5c, 0x57a062, 0x86b05a][i % 3]);
            }
        }
        // Sheep on the hill. Now and then one takes a few steps.
        for i in 0..6 {
            let k = |m: f32| (i as f32 * m + 0.21).fract();
            let walk = 0.35 * smoothstep(-0.5, 0.5, (self.t * 0.16 + 5.0 * k(0.37)).sin()) * self.s / self.sky.w;
            let x = 0.788 + 0.012 * i as f32 + walk;
            self.sheep(self.on(x, mid(x).max(0.0) * (0.08 + 0.36 * k(0.618)), 0.42), self.t * 0.5 + 9.0 * k(0.21));
        }
        self.pier(self.on(0.700, 0.0, 0.80));
        let near = self.left_shore(1.25);
        self.ground(0.0, 0.21, &near, self.haze(0.02), self.haze(0.22));
        self.firs(&near, 13, 0.0);
        self.lighthouse(self.on(0.075, near(0.075) - 0.12, 1.0));
    }

    fn palms(&self) {
        // A volcano, asleep but for a little smoke.
        let cone = |x: f32| {
            let d = (x - 0.80).abs() * self.sky.w / self.s;
            // The rim of the crater is higher than its middle.
            let rim = 3.72 - 0.26 * (1.0 - (d / 0.55).powi(2)).max(0.0);
            (5.2 - (d + 0.35).powf(0.8) * 1.75).min(rim) + 0.08 * self.ridge(x, 1.0, 0.5)
        };
        self.ground(0.50, 1.0, &cone, mix_color(self.haze(0.45), self.tint(0x6a6f78, 0.3), 0.5), self.haze(0.70));
        for i in 0..7 {
            let k = (self.t * 0.10 + i as f32 / 7.0).fract();
            let at = self.on(0.80, 3.40, 1.0).point(1.8 * k * k + 0.2 * (k * 9.0 + i as f32).sin(), -2.6 * k);
            let r = self.s * (0.25 + 0.95 * k);
            art().puff(
                at,
                r,
                r * 0.8,
                with_alpha(multiply(rgb(0xf4f6f8), self.light.ship), 0.80 * (1.0 - k) * (k * 8.0).min(1.0)),
            );
        }
        let mid = self.hills(1.35, 3.0);
        self.ground(0.0, 1.0, &mid, self.haze(0.25), self.haze(0.45));
        let sand = |x: f32| (mid(x) * 0.42).min(0.32) + 0.03;
        let beach = self.tint(0xf4dfa8, 0.15);
        self.ground(0.0, 0.33, &sand, beach, darker(beach, 0.9));
        self.ground(0.60, 1.0, &sand, beach, darker(beach, 0.9));
        for (x, size) in [(0.69, 0.62), (0.735, 0.72), (0.79, 0.58), (0.90, 0.7), (0.17, 0.6)] {
            self.hut(self.on(x, sand(x) * 0.5, size));
        }
        for i in 0..9 {
            let k = |m: f32| (i as f32 * m + 0.21).fract();
            let x = 0.66 + 0.34 * k(0.618);
            self.palm(self.on(x, sand(x), 0.55 + 0.3 * k(0.37)), k(0.754) - 0.5);
        }
        // Parasols on the beach, and a jetty with a boat.
        for (i, x) in [0.716, 0.765, 0.822, 0.853].into_iter().enumerate() {
            self.parasol(self.on(x, 0.03, 0.62), [0xe8483a, 0x2f9fb8, 0xffb52e][i % 3]);
        }
        self.jetty(self.on(0.672, 0.0, 0.75));
        let near = self.left_shore(0.75);
        let shade = self.tint(0xf0d79a, 0.05);
        self.ground(0.0, 0.21, &near, shade, darker(shade, 0.8));
        for (x, size, bend) in [(0.02, 1.35, 0.5), (0.055, 1.75, -0.35), (0.095, 1.45, 0.55), (0.14, 1.05, 0.3)] {
            self.palm(self.on(x, near(x) - 0.1, size), bend);
        }
        self.parasol(self.on(0.118, near(0.118) - 0.30, 0.85), 0xe8483a);
    }

    fn windmills(&self) {
        let mid = self.hills(1.1, 8.0);
        self.ground(0.0, 1.0, &mid, self.haze(0.40), self.haze(0.62));
        self.houses(&mid, 11, [0xc97b5a, 0xf3e4cf, 0xb96a50], [0x7b4a3c, 0x5c4a4e, 0x934b3a], 0.35);
        for (x, size, turn) in [(0.758, 1.05, 0.0), (0.845, 0.85, 1.0), (0.93, 0.9, 2.0), (0.185, 0.6, 0.5)] {
            self.windmill(self.on(x, mid(x) * 0.75, size), turn);
        }
        for i in 0..12 {
            let k = |m: f32| (i as f32 * m + 0.27).fract();
            let x = if i % 4 == 0 { 0.20 + 0.07 * k(0.618) } else { 0.68 + 0.32 * k(0.618) };
            self.tree(self.on(x, mid(x).max(0.0) * 0.8, 1.0), 0.12 + 0.08 * k(0.37), [0x6f9a4c, 0x8aae54][i % 2]);
        }
        // Tall narrow houses along the quay, no two alike.
        for i in 0..8 {
            let k = |m: f32| (i as f32 * m + 0.19).fract();
            let p = self.on(0.760, 0.0, 1.0).point(0.50 * i as f32, 0.0);
            self.gabled(Pen::new(p, self.s, 0.0), 0.95 + 0.45 * k(0.618), i);
        }
        self.drawbridge(self.on(0.695, 0.0, 0.80));
        // Cyclists on the quay, who come back the other way.
        for (i, (speed, coat)) in [(0.42, 0xd8432c), (0.33, 0x2f6ea8)].into_iter().take(self.out(2)).enumerate() {
            let long = 0.40 * self.sky.w;
            let k = (self.t * speed * self.s / long + 0.12 + 1.55 * i as f32).rem_euclid(2.0);
            let (along, way) = if k < 1.0 { (k, 1.0) } else { (2.0 - k, -1.0) };
            let p = self.on(0.735, 0.02, 1.0).point(along * long / self.s, 0.0);
            self.cyclist(p, way, coat);
        }
        // Fields of tulips, in stripes.
        let near = self.left_shore(0.85);
        self.ground(0.0, 0.21, &near, self.haze(0.0), self.haze(0.15));
        for (i, color) in [0xe8483a, 0xffc93c, 0xf07fa8, 0xfaf0e6, 0xe8483a].into_iter().enumerate() {
            let (hi, lo) = (0.88 - 0.17 * i as f32, 0.80 - 0.17 * i as f32);
            let c = self.tint(color, 0.12);
            let n = 26;
            for j in 0..n {
                let x = |j: i32| -SHORE * 0.6 + (0.185 + SHORE * 0.6) * j as f32 / n as f32;
                let (a, b) = (x(j), x(j + 1));
                let p = |x: f32, k: f32| (x * self.sky.w, -near(x).max(0.0) * k * self.s);
                Pen::new(vec2(self.dx, self.horizon()), 1.0, 0.0).quad([p(a, hi), p(b, hi), p(b, lo), p(a, lo)], c);
            }
        }
        self.windmill(self.on(0.075, near(0.075) - 0.1, 1.6), 0.7);
    }

    fn domes(&self) {
        self.far_mountains(1.2, 6.0);
        let mid = self.hills(1.0, 2.0);
        self.ground(0.0, 1.0, &mid, self.haze(0.35), self.haze(0.55));
        self.houses(&mid, 34, [0xf4dcb8, 0xe8c49a, 0xf7ead2], [0xdcb98c, 0xcfa679, 0xe6cda6], 0.25);
        for (x, size) in [(0.70, 0.9), (0.77, 1.35), (0.86, 1.0), (0.96, 1.2), (0.18, 0.7)] {
            self.dome(self.on(x, mid(x).max(0.0) * 0.5, size));
        }
        // Camels in a line, along the beach and round again.
        for i in 0..self.out(4) {
            let wide = 0.50 * self.sky.w + 6.0 * self.s;
            let along = (self.t * 0.24 * self.s + 0.30 * self.sky.w - i as f32 * 1.35 * self.s).rem_euclid(wide);
            let p = self.on(0.58, 0.02, 0.62).point(along / (0.62 * self.s), 0.0);
            // Where the beach begins they come up over its edge, in windows wide enough to see it.
            let near = smoothstep(0.0, 2.0, along / self.s);
            self.camel(Pen::new(p, self.s * near * if i == 3 { 0.45 } else { 0.62 }, 0.0), i);
        }
        let near = self.left_shore(0.8);
        self.ground(0.0, 0.21, &near, self.haze(0.0), self.haze(0.2));
        self.dome(self.on(0.075, near(0.075) - 0.1, 1.9));
        for (x, size) in [(0.015, 0.8), (0.14, 0.65), (0.165, 0.5)] {
            self.palm(self.on(x, near(x) - 0.05, size * 1.3), 0.3);
        }
    }

    fn castle(&self) {
        self.far_mountains(1.7, 4.0);
        // Cliffs: steep steps, flat on top.
        let step = |x: f32| {
            let k = hump(x, 0.86, 0.23) * 3.1 + 0.25 * self.ridge(x, 3.0, 1.2);
            let f = k.fract();
            k.floor() + if f < 0.75 { f * 0.25 } else { 0.19 + (f - 0.75) * 3.24 }
        };
        self.ground(0.60, 1.0, &step, self.haze(0.18), self.haze(0.45));
        // Trees along the tops of the cliffs.
        for i in 0..22 {
            let k = |m: f32| (i as f32 * m + 0.33).fract();
            let x = 0.68 + 0.32 * k(0.618);
            if (x - 0.775).abs() * self.sky.w > 1.35 * self.s {
                let green = [0x3c6a50, 0x4d7a54, 0x31584a][i % 3];
                self.tree(self.on(x, step(x) - 0.06, 1.0), 0.13 + 0.10 * k(0.37), green);
            }
        }
        // A road with torches winds up to the gate.
        let top = step(0.775);
        let road = |k: f32| {
            let turn = [(-0.9, 0.30), (1.5, 0.42), (-1.2, 0.66), (0.7, 0.84), (-0.10, 1.0)];
            let i = ((k * 4.0) as usize).min(3);
            let f = smoothstep(0.0, 1.0, k * 4.0 - i as f32);
            // Flatter near the bends, so that it seems to turn.
            (mix(turn[i].0, turn[i + 1].0, f), -mix(turn[i].1, turn[i + 1].1, k * 4.0 - i as f32) * top)
        };
        let p = self.on(0.775, 0.0, 1.0);
        let path = self.tint(0xd9c8a4, 0.25);
        for i in 0..64 {
            let ((x0, y0), (x1, y1)) = (road(i as f32 / 64.0), road((i + 1) as f32 / 64.0));
            p.line(x0, y0, x1, y1, 0.13 - 0.05 * i as f32 / 64.0, path);
        }
        for i in 0..9 {
            let (x, y) = road((i as f32 + 0.5) / 9.0);
            let flicker = 0.9 + 0.1 * (self.t * 4.0 + i as f32 * 2.0).sin();
            p.line(x, y, x, y - 0.20, 0.03, self.tint(0x3a302c, 0.1));
            p.disc(x, y - 0.23, 0.04, mix_color(self.tint(0x8a6a50, 0.1), rgb(0xffd27a), self.light.lamps));
            self.gleam(p.point(x, y - 0.23), 0.55 * flicker, 0.75);
        }
        self.keep(self.on(0.775, step(0.775) - 0.1, 0.85));
        let low = |x: f32| 0.35 + 0.15 * self.ridge(x, 7.0, 1.5);
        self.houses(&low, 14, [0xd9d2c4, 0xc7bfae, 0xe6ddcb], [0x5a6470, 0x6a5a58, 0x4c5866], 0.1);
        self.watchtower(self.on(0.655, 0.0, 0.80));
        let near = self.left_shore(2.0);
        self.ground(0.0, 0.21, &near, self.haze(0.0), self.haze(0.25));
        self.firs(&near, 8, 0.12);
        self.lighthouse(self.on(0.075, near(0.075) - 0.15, 0.72));
    }

    fn ice(&self) {
        let snow = |t: f32| mix_color(self.tint(0xf4f9ff, 0.0), self.light.low, t);
        let rock = |t: f32| mix_color(self.tint(0x6d86a4, 0.0), self.light.low, t);
        let far = |x: f32| 0.5 + 3.0 * self.peaks(x, 0.4, 3.4) * (0.45 + (x - 0.44).abs() * 1.3);
        self.ground(0.0, 1.0, &far, snow(0.42), rock(0.60));
        let mid = |x: f32| ((x - 0.42).abs() / 0.5).powf(1.3) * (0.7 + 2.0 * self.peaks(x, 7.7, 2.1)) - 0.15;
        self.ground(0.0, 1.0, &mid, snow(0.12), rock(0.35));
        for (x, size) in [(0.70, 0.62), (0.745, 0.75), (0.80, 0.6), (0.88, 0.7)] {
            self.cabin(self.on(x, 0.05, size));
        }
        // Ice by the shore, with people skating on it.
        let p = self.on(0.760, 0.0, 1.0);
        p.quad([(-1.95, 0.05), (1.95, 0.05), (1.65, -0.13), (-1.70, -0.13)], mix_color(snow(0.0), rgb(0x9fdcf4), 0.35));
        for (i, coat) in [0xe0483a, 0xf0b030, 0x4fae7a].into_iter().take(self.out(3)).enumerate() {
            let own = self.t * (0.42 + 0.07 * i as f32) + 2.1 * i as f32;
            let at = p.point(1.45 * own.sin(), 0.02 - 0.05 * i as f32);
            self.skater(at, own.cos(), coat);
        }
        let near = self.left_shore(1.0);
        self.ground(0.0, 0.21, &near, snow(0.0), rock(0.25));
        self.firs(&near, 12, 0.55);
        self.cabin(self.on(0.075, near(0.075) - 0.1, 1.15));
        let yard = self.on(0.075, near(0.075) - 0.16, 1.0).point(1.05, 0.0);
        self.snowman(Pen::new(yard, self.s, 0.0));
        for (x, size, way, own) in [(0.132, 0.72, 1.0, 0.0), (0.158, 0.60, -1.0, 2.5)] {
            self.reindeer(self.on(x, near(x) - 0.05, size), way, own);
        }
        // Ice adrift.
        for (x, size) in [(0.215, 0.7), (0.655, 0.5), (0.845, 0.95)] {
            let bob = (self.t * 0.8 + x * 40.0).sin() * 0.03;
            let p = self.on(x, bob - 0.12, size);
            let (lit, dark) = (snow(0.05), mix_color(rock(0.1), rgb(0x5fb4d8), 0.35));
            p.quad([(-1.0, 0.0), (-0.75, -0.55), (-0.1, -1.05), (0.0, 0.0)], dark);
            p.quad([(-0.1, -1.05), (0.35, -0.7), (0.95, 0.0), (0.0, 0.0)], lit);
            p.triangle([(-0.75, -0.55), (-0.1, -1.05), (-0.25, -0.45)], lit);
        }
    }

    /// A big city: towers with lit windows, and a wheel on the pier.
    fn city(&self) {
        // A pale row far off, then a nearer one.
        let l = &self.light;
        let k = |i: usize, m: f32| (i as f32 * m + 0.29).fract();
        for i in 0..46 {
            let x = -0.08 + 1.16 * (i as f32 + 0.7 * k(i, 0.618)) / 46.0;
            let side = ((x - 0.44).abs() / 0.5).min(1.2);
            let high = (0.5 + 1.9 * k(i, 0.377)) * (0.35 + 0.9 * side);
            let p = self.on(x, 0.0, 1.0);
            let c = mix_color(self.haze(0.45), l.low, 0.35);
            p.rect(-0.30, -high, 0.60, high, mix_color(c, l.mid, 0.35));
        }
        let mid = self.hills(0.35, 3.0);
        self.ground(0.0, 1.0, &mid, self.haze(0.15), self.haze(0.30));
        for i in 0..21 {
            // More of them at the right, highest round the middle of that side.
            let x = if i % 4 == 0 { 0.175 + 0.10 * k(i, 0.618) } else { 0.665 + 0.36 * (i as f32 / 21.0) };
            let peak = 1.0 - ((x - 0.80).abs() / 0.24).min(0.8);
            let high = if x < 0.5 { 0.7 + 0.8 * k(i, 0.754) } else { 1.1 + 2.7 * peak * (0.35 + 0.65 * k(i, 0.754)) };
            self.tower(self.on(x, -0.05, 1.0), 0.56 + 0.32 * k(i, 0.41), high, i);
        }
        let near = self.left_shore(0.45);
        self.ground(0.0, 0.21, &near, self.haze(0.0), self.haze(0.10));
        for (i, (x, high)) in [(-0.02, 2.6), (0.015, 1.7), (0.155, 1.1)].into_iter().enumerate() {
            self.tower(self.on(x, near(x) - 0.12, 1.0), 0.85, high, i + 40);
        }
        self.wheel(self.on(0.088, near(0.088) - 0.08, 1.0));
    }

    /// One tower, with the pen at the middle of its foot.
    fn tower(&self, p: Pen, wide: f32, high: f32, own: usize) {
        let k = |m: f32| (own as f32 * m + 0.17).fract();
        let wall = self.tint([0x5a608c, 0x6b5a86, 0x4c6688, 0x77607c][own % 4], 0.22);
        let (dark, half) = (darker(wall, 0.72), wide / 2.0);
        // Its roof: flat, stepped or pointed.
        match own % 3 {
            0 => {
                p.rect(-half * 0.6, -high - 0.22, wide * 0.6, 0.24, wall);
                p.rect(half * 0.1, -high - 0.22, half * 0.5, 0.24, dark);
            }
            1 => {
                p.triangle([(-half, -high), (half, -high), (0.0, -high - wide * 0.55)], wall);
                p.triangle([(half * 0.3, -high), (half, -high), (0.0, -high - wide * 0.55)], dark);
            }
            _ => {}
        }
        p.rect(-half, -high, wide, high, wall);
        p.rect(half * 0.3, -high, half * 0.7, high, dark);
        if high > 2.2 {
            // A mast with a red light that comes and goes slowly.
            let top = -high - if own % 3 == 1 { wide * 0.55 } else { 0.2 };
            p.rect(-0.02, top - 0.55, 0.04, 0.55, dark);
            let on = 0.55 + 0.45 * (self.t * 1.3 + k(0.618) * 9.0).sin();
            art().shine(p.point(0.0, top - 0.55), self.s * 0.30, with_alpha(rgb(0xff4030), on * self.light.lamps));
        }
        let across = ((wide - 0.10) / 0.15) as i32;
        let step = (wide - 0.10) / across as f32;
        for row in 0..((high - 0.15) / 0.21) as i32 {
            for col in 0..across {
                let n = (own as i32 * 31 + row * 7 + col * 13) as f32 * 0.618_034;
                let lit = n.fract() < 0.55;
                let glass = if lit {
                    let warm = [rgb(0xffd27a), rgb(0xffe9b8), rgb(0xffb860), rgb(0xbfe4ff)][(n * 7.0) as usize % 4];
                    mix_color(darker(wall, 0.8), warm, 0.88 * self.light.lamps)
                } else {
                    darker(wall, 0.62)
                };
                p.rect(
                    -half + 0.05 + step * (col as f32 + 0.2),
                    -high + 0.12 + 0.21 * row as f32,
                    step * 0.6,
                    0.11,
                    glass,
                );
            }
        }
        if own % 2 == 0 {
            self.gleam(p.point(0.0, -high * 0.45), 0.7 * high.min(2.4), 0.20);
        }
    }

    /// A great wheel with coloured lights, turning slowly.
    fn wheel(&self, p: Pen) {
        let steel = self.tint(0xd8d4ea, 0.15);
        let (r, hub) = (1.45, -1.85);
        for side in [-1.0, 1.0] {
            p.line(side * 0.75, 0.05, 0.0, hub, 0.09, darker(steel, 0.75));
        }
        let turn = self.t * 0.12;
        let n = 12;
        let at = |i: f32, r: f32| {
            let a = turn + i * 2.0 * PI / n as f32;
            (r * a.cos(), hub + r * a.sin())
        };
        for i in 0..n {
            let a = at(i as f32, r);
            p.line(0.0, hub, a.0, a.1, 0.03, with_alpha(steel, 0.75));
        }
        for i in 0..4 * n {
            let (i0, i1) = (i as f32 / 4.0, (i + 1) as f32 / 4.0);
            for (r, thick) in [(r, 0.06), (r - 0.18, 0.03)] {
                let (a, b) = (at(i0, r), at(i1, r));
                p.line(a.0, a.1, b.0, b.1, thick, steel);
            }
        }
        let colours = [rgb(0xff5a6e), rgb(0xffd24a), rgb(0x5ce0c0), rgb(0x7aa8ff)];
        for i in 0..n {
            // The cabins hang straight down.
            let (x, y) = at(i as f32, r);
            let c = colours[i as usize % 4];
            p.rect(x - 0.12, y + 0.03, 0.24, 0.20, multiply(c, mix_color(WHITE, self.light.ship, 0.5)));
            p.rect(x - 0.08, y + 0.07, 0.16, 0.07, rgb(0xfff0c0));
            art().shine(p.point(x, y), self.s * 0.34, with_alpha(c, 0.65 * self.light.lamps));
        }
        p.disc(0.0, hub, 0.13, steel);
        self.gleam(p.point(0.0, hub), 2.6, 0.22);
    }

    fn gate(&self) {
        // One great mountain with snow on it.
        let slope = |x: f32| {
            let d = (x - 0.79).abs() * self.sky.w / self.s;
            4.9 * (-(d / 3.3).powf(1.15)).exp() - 0.12
        };
        let mount = |x: f32| slope(x).min(4.05 + 0.05 * self.ridge(x, 2.0, 0.3));
        self.ground(0.40, 1.0, &mount, self.haze(0.50), self.haze(0.85));
        let (snow, clear) = (mix_color(WHITE, self.light.low, 0.35), mix_color(self.haze(0.50), self.light.low, 0.2));
        let n = 72;
        let p = Pen::new(vec2(self.dx, self.horizon()), 1.0, 0.0);
        // Its lower edge runs down the gullies, no two of them alike: how far across, and how high.
        const EDGE: [(f32, f32); 15] = [
            (-1.80, 3.60),
            (-1.42, 2.36),
            (-1.18, 2.92),
            (-0.98, 2.50),
            (-0.80, 3.05),
            (-0.52, 2.72),
            (-0.30, 3.22),
            (-0.08, 2.34),
            (0.12, 3.08),
            (0.30, 2.80),
            (0.46, 3.18),
            (0.78, 2.46),
            (1.02, 2.95),
            (1.36, 2.30),
            (1.80, 3.60),
        ];
        for i in 0..n {
            let across = |i: i32| (i as f32 / n as f32 - 0.5) * 3.6;
            let at = |i: i32| 0.79 + across(i) * self.s / self.sky.w;
            let edge = |i: i32| {
                let x = across(i);
                let j = EDGE.iter().rposition(|e| e.0 <= x).unwrap_or(0).min(EDGE.len() - 2);
                let ((x0, y0), (x1, y1)) = (EDGE[j], EDGE[j + 1]);
                mix(y0, y1, smoothstep(x0, x1, x))
            };
            let (a, b) = (at(i), at(i + 1));
            let (ha, hb) = (mount(a), mount(b));
            if ha > edge(i) || hb > edge(i + 1) {
                let y = |h: f32| -h * self.s;
                let q = [
                    (a * self.sky.w, y(ha)),
                    (b * self.sky.w, y(hb)),
                    (b * self.sky.w, y(edge(i + 1).min(hb))),
                    (a * self.sky.w, y(edge(i).min(ha))),
                ];
                p.shaded(q, [snow, snow, mix_color(snow, clear, 0.35), mix_color(snow, clear, 0.35)]);
            }
        }
        let mid = self.hills(1.25, 1.0);
        self.ground(0.0, 1.0, &mid, self.haze(0.30), self.haze(0.55));
        self.houses(&mid, 16, [0xf3ead9, 0xe6d9c4, 0xd8c8b2], [0x4a5560, 0x5a5058, 0x3f4c58], 0.15);
        self.pagoda(self.on(0.725, mid(0.725) * 0.6, 0.85));
        for i in 0..8 {
            let k = |m: f32| (i as f32 * m + 0.4).fract();
            let x = 0.67 + 0.33 * k(0.618);
            self.cherry(self.on(x, mid(x).max(0.0) * 0.35, 0.42 + 0.2 * k(0.37)));
        }
        let near = self.left_shore(1.0);
        self.ground(0.0, 0.15, &|x| near(x * 1.4), self.haze(0.0), self.haze(0.2));
        for (x, size) in [(0.012, 1.25), (0.05, 0.95)] {
            self.cherry(self.on(x, near(x * 1.4) - 0.1, size));
        }
        self.torii(self.on(0.115, -0.35, 1.35));
        self.streamers(self.on(0.165, 0.0, 1.0));
        // Nobody flies a kite in a storm.
        if self.storm {
            return;
        }
        for (x, up, size, colors) in
            [(0.700, 5.6, 0.62, [0xe8483a, 0xffd25a]), (0.815, 6.5, 0.50, [0x3f8fd0, 0xfff3e6])]
        {
            self.kite(x, up, size, colors);
        }
    }

    /// A round tree, as high as about three times `r`.
    fn tree(&self, p: Pen, r: f32, green: u32) {
        p.rect(-0.04, -r, 0.08, r, self.tint(0x6a4c34, 0.25));
        p.disc(-r * 0.6, -r * 1.2, r * 0.75, self.tint(green, 0.22));
        p.disc(r * 0.6, -r * 1.15, r * 0.7, darker(self.tint(green, 0.22), 0.88));
        p.disc(0.0, -r * 1.75, r * 0.8, darker(self.tint(green, 0.18), 1.08));
    }

    /// A tower on a rock in the sea, with a bridge of stone arches to the land at the right.
    fn watchtower(&self, p: Pen) {
        let (wall, shade) = (self.tint(0xb9b3a6, 0.18), self.tint(0x7c7a78, 0.18));
        let rock = self.tint(0x5c5a5e, 0.10);
        // The arches: a wall with round gaps, so built from strips.
        let (from, to, arches) = (0.30, 2.30, 2.0);
        let n = 48;
        for i in 0..n {
            let x = |i: i32| mix(from, to, i as f32 / n as f32);
            let foot = |x: f32| {
                let k = ((x - from) / (to - from) * arches).fract() * 2.0 - 1.0;
                let open = (1.0 - (k / 0.80).powi(2)).max(0.0).sqrt();
                if k.abs() < 0.80 {
                    -0.20 - 0.42 * open
                } else {
                    0.05
                }
            };
            let (a, b) = (x(i), x(i + 1));
            let y = foot((a + b) / 2.0);
            p.quad([(a, -0.85), (b, -0.85), (b, y), (a, y)], if y > 0.0 { shade } else { wall });
        }
        p.rect(from, -0.92, to - from, 0.09, darker(wall, 1.10));
        p.quad([(-0.75, 0.05), (0.75, 0.05), (0.48, -0.42), (-0.50, -0.36)], rock);
        p.rect(-0.32, -2.10, 0.64, 1.80, wall);
        p.rect(-0.32, -2.10, 0.22, 1.80, shade);
        for i in 0..4 {
            p.rect(-0.42 + 0.24 * i as f32, -2.32, 0.13, 0.16, wall);
        }
        p.rect(-0.42, -2.18, 0.85, 0.14, wall);
        let glass = mix_color(self.tint(0x3a4450, 0.2), rgb(0xffcf73), self.light.lamps);
        p.rect(0.02, -1.75, 0.10, 0.24, glass);
        p.rect(0.02, -1.20, 0.10, 0.24, glass);
        // A fire on the top.
        self.gleam(p.point(0.02, -2.35), 1.3, 0.8);
        let high = 0.30 + 0.05 * (self.t * 7.0).sin() + 0.03 * (self.t * 11.0).sin();
        p.triangle([(-0.13, -2.20), (0.15, -2.20), (0.02, -2.22 - high)], rgb(0xff8a3c));
        p.triangle([(-0.06, -2.20), (0.09, -2.20), (0.02, -2.20 - high * 0.6)], rgb(0xffe08a));
    }

    /// A narrow house by a canal, `high` squares to the foot of its gable.
    fn gabled(&self, p: Pen, high: f32, which: usize) {
        let wall = [0xb8553e, 0xe9d5b0, 0x2f4a66, 0xd98a4a, 0x8c4236, 0xf4ead8, 0x6f8a68, 0xc46a48][which % 8];
        let (wall, trim) = (self.tint(wall, 0.18), self.tint(0xfff6e8, 0.18));
        let glass = mix_color(self.tint(0x4c6a7c, 0.2), rgb(0xffd27a), self.light.lamps);
        p.rect(-0.24, -high, 0.48, high + 0.03, wall);
        let up = |y: f32| -high - y;
        match which % 3 {
            0 => {
                // Steps.
                for (half, y) in [(0.24, 0.10), (0.165, 0.20), (0.09, 0.31)] {
                    p.rect(-half, up(y), 2.0 * half, 0.13, wall);
                    p.rect(-half - 0.012, up(y), 2.0 * half + 0.024, 0.025, trim);
                }
            }
            1 => {
                // A bell.
                p.quad([(-0.24, up(0.0)), (0.24, up(0.0)), (0.13, up(0.17)), (-0.13, up(0.17))], wall);
                p.rect(-0.13, up(0.26), 0.26, 0.12, wall);
                p.ellipse(0.0, up(0.26), 0.15, 0.06, 0.0, trim);
            }
            _ => {
                p.triangle([(-0.27, up(-0.01)), (0.27, up(-0.01)), (0.0, up(0.34))], self.tint(0x6a4038, 0.18));
                p.triangle([(-0.20, up(0.0)), (0.20, up(0.0)), (0.0, up(0.26))], wall);
            }
        }
        p.rect(-0.24, -high, 0.48, 0.03, trim);
        let floors = (high / 0.33) as i32;
        for i in 0..floors {
            let y = -high + 0.10 + 0.31 * i as f32;
            for x in [-0.15, 0.04] {
                if i == floors - 1 && x < 0.0 {
                    p.rect(x - 0.01, -0.28, 0.13, 0.30, self.tint(0x3f5a4c, 0.15));
                } else {
                    p.rect(x - 0.015, y - 0.015, 0.14, 0.20, trim);
                    p.rect(x, y, 0.11, 0.17, glass);
                }
            }
        }
    }

    /// A wooden drawbridge between two banks of brick. It opens and closes slowly.
    fn drawbridge(&self, p: Pen) {
        let (paint, shade) = (self.tint(0x3f6f62, 0.08), self.tint(0x4a4a48, 0.10));
        let brick = self.tint(0xa8604a, 0.15);
        let open = 0.85 * smoothstep(0.35, 0.80, (self.t * 0.22).sin());
        // The canal goes inland between them.
        let far = mix_color(self.light.far, self.light.low, 0.35);
        p.quad([(-0.95, 0.05), (0.95, 0.05), (0.55, -0.24), (-0.55, -0.24)], far);
        for (side, x) in [(-1.0, -0.85), (1.0, 0.85)] {
            p.rect(x + if side < 0.0 { -0.95 } else { -0.05 }, -0.32, 1.0, 0.36, brick);
            p.rect(x + if side < 0.0 { -0.98 } else { -0.08 }, -0.38, 1.06, 0.07, shade);
            // The posts and the beam on top, which tips as the road goes up.
            p.rect(x - 0.05, -1.55, 0.10, 1.20, paint);
            let (sin, cos) = open.sin_cos();
            let turn = |r: f32, y: f32| (x - side * r * cos, y - r * sin);
            let (tip, back) = (turn(0.72, -1.55), turn(-0.50, -1.55));
            p.line(tip.0, tip.1, back.0, back.1, 0.08, paint);
            p.rect(back.0 - 0.10, back.1 - 0.08, 0.20, 0.16, shade);
            let road = turn(0.84, -0.38);
            p.line(x, -0.38, road.0, road.1, 0.08, self.tint(0x8a6444, 0.10));
            let hold = turn(0.66, -0.38);
            p.line(tip.0, tip.1, hold.0, hold.1, 0.025, shade);
        }
    }

    /// Someone on a bicycle, riding to the right (1) or to the left (-1).
    fn cyclist(&self, at: Vec2, way: f32, coat: u32) {
        let p = Pen::new(at, self.s * 0.50, 0.0);
        let x = |x: f32| x * way;
        let dark = self.tint(0x2a2c30, 0.10);
        let turn = self.t * 3.0;
        for wheel in [-0.36, 0.36] {
            let n = 14;
            for i in 0..n {
                let on = |i: i32| {
                    let a = i as f32 / n as f32 * 2.0 * PI;
                    (x(wheel) + 0.23 * a.cos(), -0.23 + 0.23 * a.sin())
                };
                let ((x0, y0), (x1, y1)) = (on(i), on(i + 1));
                p.line(x0, y0, x1, y1, 0.045, dark);
            }
        }
        for (x0, y0, x1, y1) in [(-0.36, -0.23, -0.12, -0.58), (-0.12, -0.55, 0.26, -0.55), (0.36, -0.23, 0.24, -0.72)]
        {
            p.line(x(x0), y0, x(x1), y1, 0.045, dark);
        }
        for leg in [0.0, PI] {
            let foot = (0.02 + 0.10 * (turn + leg).cos(), -0.20 + 0.10 * (turn + leg).sin());
            let knee = (0.12 + 0.3 * foot.0, -0.48 + 0.3 * (foot.1 + 0.20));
            p.line(x(-0.13), -0.68, x(knee.0), knee.1, 0.10, dark);
            p.line(x(knee.0), knee.1, x(foot.0), foot.1, 0.08, dark);
        }
        let coat = self.tint(coat, 0.05);
        p.line(x(-0.13), -0.68, x(0.0), -1.05, 0.21, coat);
        p.line(x(0.0), -1.02, x(0.24), -0.76, 0.08, coat);
        p.disc(x(0.05), -1.27, 0.12, self.tint(0xf0c8a0, 0.05));
        p.ellipse(x(0.01), -1.34, 0.13, 0.08, 0.0, self.tint(0x5a3a28, 0.05));
    }

    /// A parasol in stripes, with a beach chair in its shade.
    fn parasol(&self, p: Pen, color: u32) {
        let (color, pale) = (self.tint(color, 0.08), self.tint(0xfff6e8, 0.08));
        let wood = self.tint(0x9a6b42, 0.10);
        p.line(0.0, 0.0, 0.08, -1.10, 0.05, wood);
        if self.storm {
            // Shut and tied, and the chair is gone.
            p.quad([(0.02, -1.42), (0.12, -1.42), (0.17, -0.72), (0.00, -0.70)], color);
            p.rect(0.02, -0.92, 0.13, 0.06, pale);
            return;
        }
        // The cloth, in six strips that lean with the pole.
        let edge = |k: f32| {
            let a = PI * (1.0 - k);
            (0.08 + 0.66 * a.cos(), -0.98 - 0.06 * (k * 6.0 * PI).sin().abs() + 0.06 * a.cos())
        };
        for i in 0..6 {
            let (a, b) = (edge(i as f32 / 6.0), edge((i + 1) as f32 / 6.0));
            let up = |q: (f32, f32)| (0.06 + (q.0 - 0.08) * 0.62, -1.27 + 0.04 * (q.0 - 0.08));
            let c = darker(if i % 2 == 0 { color } else { pale }, 0.86 + 0.03 * i as f32);
            p.quad([a, b, up(b), up(a)], c);
            p.triangle([up(a), up(b), (0.04, -1.42)], c);
        }
        p.line(0.30, -0.08, 0.80, -0.16, 0.06, wood);
        p.line(0.80, -0.16, 1.02, -0.52, 0.06, color);
        p.line(0.30, -0.12, 0.80, -0.20, 0.05, color);
        for x in [0.38, 0.78] {
            p.line(x, -0.10, x, 0.02, 0.04, wood);
        }
    }

    /// A jetty of planks with a small boat tied to it.
    fn jetty(&self, p: Pen) {
        let (wood, dark) = (self.tint(0xb98a5a, 0.10), self.tint(0x7a5638, 0.10));
        for i in 0..5 {
            p.rect(-1.10 + 0.52 * i as f32, -0.36, 0.07, 0.42, dark);
        }
        p.rect(-1.18, -0.28, 2.30, 0.09, wood);
        let bob = 0.02 * (self.t * 1.3).sin();
        p.quad([(-2.35, -0.22 + bob), (-1.25, -0.22 + bob), (-1.42, 0.06), (-2.15, 0.06)], self.tint(0x2f9fb8, 0.08));
        p.rect(-2.38, -0.26 + bob, 1.16, 0.06, self.tint(0xfff6e8, 0.08));
        p.line(-1.27, -0.22 + bob, -1.08, -0.34, 0.025, dark);
    }

    /// Someone on skates. `way` is the speed, with its direction.
    fn skater(&self, at: Vec2, way: f32, coat: u32) {
        let side = if way < 0.0 { -1.0 } else { 1.0 };
        let p = Pen::new(at, self.s * 0.52, 0.10 * way);
        let x = |x: f32| x * side;
        let (dark, coat) = (self.tint(0x2c3446, 0.0), self.tint(coat, 0.0));
        // One leg pushes away behind, the more the faster.
        let push = 0.30 * way.abs() * (0.6 + 0.4 * (self.t * 2.4).sin());
        p.line(x(0.0), -0.50, x(0.06), 0.0, 0.10, dark);
        p.line(x(0.0), -0.50, x(-push), -0.03 - 0.4 * push, 0.10, dark);
        p.line(x(0.02), -0.50, x(0.06), -0.82, 0.22, coat);
        p.line(x(0.04), -0.80, x(-0.24), -0.60, 0.08, coat);
        p.line(x(0.06), -0.80, x(0.30), -0.66, 0.08, coat);
        p.disc(x(0.08), -1.04, 0.11, self.tint(0xf0c8a0, 0.0));
        p.ellipse(x(0.07), -1.12, 0.12, 0.07, 0.0, coat);
        p.disc(x(0.06), -1.20, 0.045, self.tint(0xffffff, 0.0));
        p.line(x(0.04), -0.92, x(-0.22 - 0.16 * way.abs()), -0.88, 0.06, self.tint(0xfff0d8, 0.0));
    }

    fn snowman(&self, p: Pen) {
        let (snow, shade) = (self.tint(0xffffff, 0.0), self.tint(0xb9cbe4, 0.0));
        let dark = self.tint(0x2a2c38, 0.0);
        for (y, r) in [(-0.20, 0.25), (-0.54, 0.18), (-0.80, 0.13)] {
            p.disc(-0.02, y, r, shade);
            p.disc(0.02, y - 0.01, r * 0.90, snow);
        }
        p.line(-0.16, -0.58, -0.42, -0.74, 0.03, dark);
        p.line(0.18, -0.58, 0.42, -0.70, 0.03, dark);
        p.rect(-0.14, -0.72, 0.30, 0.07, self.tint(0xe0483a, 0.0));
        p.rect(0.07, -0.70, 0.07, 0.20, self.tint(0xe0483a, 0.0));
        p.rect(-0.17, -0.94, 0.36, 0.04, dark);
        p.rect(-0.10, -1.14, 0.22, 0.22, dark);
        p.triangle([(0.03, -0.82), (0.03, -0.77), (0.20, -0.78)], self.tint(0xff9040, 0.0));
        for x in [-0.04, 0.06] {
            p.disc(x, -0.85, 0.018, dark);
        }
    }

    /// A reindeer that looks up and grazes by turns.
    fn reindeer(&self, p: Pen, way: f32, own: f32) {
        let (coat, dark) = (self.tint(0x9a7250, 0.05), self.tint(0x5e4434, 0.05));
        let pale = self.tint(0xf0e6d8, 0.0);
        let x = |x: f32| x * way;
        let low = smoothstep(0.1, 0.6, (self.t * 0.4 + own).sin());
        for (leg, c) in [(-0.30, dark), (0.30, dark), (-0.38, coat), (0.22, coat)] {
            p.line(x(leg), -0.55, x(leg - 0.02), 0.02, 0.075, c);
        }
        p.ellipse(x(-0.05), -0.70, 0.46, 0.20, 0.0, coat);
        p.ellipse(x(-0.05), -0.57, 0.34, 0.07, 0.0, pale);
        p.disc(x(-0.50), -0.72, 0.07, pale);
        let neck = (0.34, -0.74);
        let head = (0.64, mix(-1.16, -0.18, low));
        p.line(x(neck.0), neck.1, x(head.0 - 0.04), head.1, 0.17, coat);
        p.line(x(neck.0 + 0.04), neck.1 + 0.08, x(head.0 - 0.05), head.1 + 0.08, 0.10, pale);
        p.line(x(head.0 - 0.04), head.1, x(head.0 + 0.17), head.1 + 0.06, 0.13, coat);
        p.disc(x(head.0 + 0.20), head.1 + 0.07, 0.045, dark);
        // Antlers lean back, and forward when it grazes.
        for (lean, c) in [(-0.10, dark), (0.02, pale)] {
            let at = |back: f32, up: f32| {
                let (back, up) = (back + 0.35 * low * up, up * (1.0 - 0.25 * low));
                (x(head.0 - 0.06 + lean - back), head.1 - 0.06 - up)
            };
            for (from, to) in [
                ((0.0, 0.0), (0.16, 0.26)),
                ((0.16, 0.26), (0.06, 0.56)),
                ((0.15, 0.24), (-0.05, 0.32)),
                ((0.11, 0.40), (-0.08, 0.50)),
            ] {
                let (a, b) = (at(from.0, from.1), at(to.0, to.1));
                p.line(a.0, a.1, b.0, b.1, 0.04, c);
            }
        }
    }

    /// A white church with a pointed tower and a clock.
    fn church(&self, p: Pen) {
        let (wall, shade) = (self.tint(0xfff6e6, 0.20), self.tint(0xd8cdbd, 0.25));
        let (roof, dark) = (self.tint(0xb8503c, 0.22), self.tint(0x4a6070, 0.20));
        let glass = mix_color(self.tint(0x4c6a7c, 0.2), rgb(0xffd27a), self.light.lamps);
        p.rect(-0.20, -0.75, 1.25, 0.90, wall);
        p.quad([(-0.28, -0.72), (1.13, -0.72), (0.98, -1.22), (-0.20, -1.22)], roof);
        for x in [0.28, 0.54, 0.80] {
            p.rect(x - 0.06, -0.52, 0.12, 0.34, glass);
            p.disc(x, -0.52, 0.06, glass);
        }
        p.rect(-0.62, -1.75, 0.56, 1.90, wall);
        p.rect(-0.62, -1.75, 0.18, 1.90, shade);
        p.triangle([(-0.70, -1.73), (0.02, -1.73), (-0.34, -2.85)], dark);
        p.triangle([(-0.34, -1.73), (0.02, -1.73), (-0.34, -2.85)], darker(dark, 1.18));
        p.line(-0.34, -2.80, -0.34, -3.08, 0.035, self.tint(0xe8c050, 0.1));
        // The clock: the big hand goes round once in a minute or so.
        p.disc(-0.32, -1.42, 0.17, self.tint(0xe8c050, 0.1));
        p.disc(-0.32, -1.42, 0.135, wall);
        for (turn, long) in [(self.t * 0.1, 0.11), (self.t * 0.1 / 12.0 + 4.0, 0.075)] {
            p.line(-0.32, -1.42, -0.32 + long * turn.sin(), -1.42 - long * turn.cos(), 0.03, self.tint(0x2c3a44, 0.1));
        }
        p.rect(-0.42, -0.28, 0.20, 0.43, self.tint(0x6a4632, 0.2));
        self.gleam(p.point(0.5, -0.4), 0.8, 0.35);
    }

    /// `graze` says how low it holds its head.
    fn sheep(&self, p: Pen, graze: f32) {
        let (wool, face) = (self.tint(0xfffaf0, 0.12), self.tint(0x4a4440, 0.15));
        for x in [-0.22, -0.10, 0.12, 0.24] {
            p.rect(x, -0.22, 0.06, 0.24, face);
        }
        let shade = darker(wool, 0.86);
        p.ellipse(0.02, -0.36, 0.38, 0.21, 0.0, shade);
        for (x, y) in [(-0.22, -0.42), (0.02, -0.48), (0.24, -0.42), (-0.05, -0.38)] {
            p.disc(x, y, 0.17, wool);
        }
        let low = 0.24 * smoothstep(-0.4, 0.4, graze.sin());
        p.ellipse(0.42, -0.48 + low, 0.09, 0.14, -0.35, face);
        p.disc(0.38, -0.60 + low, 0.075, wool);
    }

    /// A wooden pier with a small crane, some crates and a lamp.
    fn pier(&self, p: Pen) {
        let (wood, dark) = (self.tint(0xa8794e, 0.12), self.tint(0x6e4c34, 0.12));
        for i in 0..7 {
            p.rect(-1.55 + 0.50 * i as f32, -0.30, 0.09, 0.34, dark);
        }
        p.rect(-1.65, -0.36, 3.30, 0.11, wood);
        p.rect(-1.65, -0.27, 3.30, 0.04, dark);
        for (x, y, c) in [(0.62, -0.36, 0xc98a4a), (0.95, -0.36, 0xd8b060), (0.78, -0.66, 0xb0744a)] {
            p.rect(x, y - 0.30, 0.31, 0.30, self.tint(c, 0.10));
            p.line(x + 0.02, y - 0.02, x + 0.29, y - 0.28, 0.035, dark);
        }
        // The crane swings a sack up and down.
        let red = self.tint(0xd8432c, 0.10);
        p.line(-0.55, -0.36, -0.55, -1.55, 0.10, red);
        p.line(-0.55, -0.95, -1.25, -1.75, 0.07, red);
        p.line(-0.55, -1.55, -1.25, -1.75, 0.035, dark);
        let down = 0.75 + 0.30 * (self.t * 0.6).sin();
        let x = -1.25 + 0.05 * (self.t * 1.7).sin();
        p.line(-1.25, -1.75, x, -1.75 + down, 0.025, dark);
        p.ellipse(x, -1.64 + down, 0.15, 0.18, 0.0, self.tint(0xe4d2a6, 0.08));
        p.line(1.50, -0.36, 1.50, -1.15, 0.05, dark);
        p.disc(1.50, -1.20, 0.09, mix_color(self.tint(0xfff0d0, 0.1), rgb(0xffd27a), self.light.lamps));
        self.gleam(p.point(1.50, -1.20), 0.9, 0.8);
    }

    /// Three carp made of cloth on a pole, full of wind.
    fn streamers(&self, p: Pen) {
        p.rect(-0.035, -3.3, 0.07, 3.35, self.tint(0x6a4a3a, 0.1));
        p.disc(0.0, -3.34, 0.09, self.tint(0xf0c050, 0.1));
        for (i, (long, body)) in [(1.55, 0x34465c), (1.30, 0xe0483a), (1.05, 0x3f8fc8)].into_iter().enumerate() {
            let y = -3.05 + 0.55 * i as f32;
            let color = self.tint(body, 0.08);
            let pale = self.tint(0xfff1e2, 0.08);
            // It hangs a little and waves more towards the tail.
            let at = |k: f32| {
                let wave = (self.t * 3.4 - k * 5.0 + i as f32).sin() * 0.10 * k;
                (0.04 + long * k, y + 0.22 * k * k + wave)
            };
            let half = |k: f32| 0.17 * (0.72 + 0.6 * k - 1.1 * k * k);
            let n = 12;
            for j in 0..n {
                let (a, b) = (j as f32 / n as f32 * 0.84, (j + 1) as f32 / n as f32 * 0.84);
                let ((xa, ya), (xb, yb)) = (at(a), at(b));
                let c =
                    if j < 2 || j % 3 == 0 { mix_color(color, pale, if j < 2 { 0.85 } else { 0.30 }) } else { color };
                p.quad([(xa, ya - half(a)), (xb, yb - half(b)), (xb, yb), (xa, ya)], c);
                p.quad([(xa, ya), (xb, yb), (xb, yb + half(b)), (xa, ya + half(a))], mix_color(c, pale, 0.55));
            }
            let ((xa, ya), (xb, yb)) = (at(0.82), at(1.0));
            p.triangle([(xa, ya), (xb, yb - 0.20), (xb - 0.08, yb)], color);
            p.triangle([(xa, ya), (xb, yb + 0.20), (xb - 0.08, yb)], darker(color, 0.85));
            let (ex, ey) = at(0.09);
            p.disc(ex, ey - 0.03, 0.055, pale);
            p.disc(ex, ey - 0.03, 0.030, self.tint(0x201c24, 0.0));
        }
    }

    /// A kite on a long line, with a tail of bows.
    fn kite(&self, x: f32, up: f32, size: f32, colors: [u32; 2]) {
        let own = x * 30.0;
        let (sway, lift) = ((self.t * 0.7 + own).sin(), (self.t * 1.1 + own).cos());
        let foot = self.on(x, 0.25, 1.0);
        let at = (1.6 + 0.35 * sway, -up - 0.25 * lift);
        let line = with_alpha(self.tint(0xfff6ea, 0.2), 0.45);
        // The line sags.
        let hang = |k: f32| (at.0 * k.powf(0.8), at.1 * k.powf(1.35));
        for i in 0..14 {
            let ((x0, y0), (x1, y1)) = (hang(i as f32 / 14.0), hang((i + 1) as f32 / 14.0));
            foot.line(x0, y0, x1, y1, 0.022, line);
        }
        let p = Pen::new(foot.point(at.0, at.1), self.s * size, 0.35 + 0.16 * sway);
        let [a, b] = colors.map(|c| self.tint(c, 0.08));
        let tail = |k: f32| (-0.25 * k + 0.22 * k * (self.t * 2.6 - k * 4.5 + own).sin(), 0.8 + 1.9 * k);
        for i in 0..16 {
            let ((x0, y0), (x1, y1)) = (tail(i as f32 / 16.0), tail((i + 1) as f32 / 16.0));
            p.line(x0, y0, x1, y1, 0.045, a);
            if i % 4 == 3 {
                p.triangle([(x1, y1), (x1 - 0.20, y1 - 0.10), (x1 - 0.20, y1 + 0.10)], b);
                p.triangle([(x1, y1), (x1 + 0.20, y1 - 0.10), (x1 + 0.20, y1 + 0.10)], b);
            }
        }
        p.triangle([(0.0, -0.75), (0.0, 0.0), (-0.58, -0.05)], a);
        p.triangle([(0.0, -0.75), (0.0, 0.0), (0.58, -0.05)], b);
        p.triangle([(-0.58, -0.05), (0.0, 0.0), (0.0, 0.85)], darker(b, 0.88));
        p.triangle([(0.58, -0.05), (0.0, 0.0), (0.0, 0.85)], darker(a, 0.88));
    }

    /// A camel that walks to the right, with a load in bright cloth.
    fn camel(&self, p: Pen, which: usize) {
        let coat = self.tint([0xb9804c, 0xc99560, 0xa8703f, 0xd0a070][which % 4], 0.10);
        let dark = darker(coat, 0.72);
        let step = self.t * 2.6 + which as f32 * 1.3;
        let bob = 0.02 * (step * 2.0).sin();
        for (x, far, turn) in [(-0.36, true, 0.0), (0.34, true, PI), (-0.44, false, PI), (0.26, false, 0.0)] {
            let swing = (step + turn).sin();
            let lift = 0.07 * (step + turn).cos().max(0.0);
            let color = if far { dark } else { coat };
            let knee = (x + 0.10 * swing + 0.03, -0.38 - lift);
            p.line(x, -0.78, knee.0, knee.1, 0.12, color);
            p.line(knee.0, knee.1, x + 0.20 * swing, -lift, 0.075, color);
        }
        let y = -0.92 + bob;
        p.line(-0.56, y - 0.02, -0.68, y + 0.36, 0.05, dark);
        p.ellipse(-0.05, y, 0.58, 0.25, 0.0, coat);
        p.ellipse(-0.08, y - 0.24, 0.26, 0.24, 0.0, coat);
        // The neck goes down and up again to the head.
        let neck = [(0.42, y + 0.02), (0.64, y + 0.06), (0.78, y - 0.14), (0.82, y - 0.48)];
        for w in neck.windows(2) {
            p.line(w[0].0, w[0].1, w[1].0, w[1].1, 0.17, coat);
            p.disc(w[1].0, w[1].1, 0.085, coat);
        }
        p.ellipse(0.94, y - 0.52, 0.20, 0.10, 0.12, coat);
        p.triangle([(0.78, y - 0.56), (0.86, y - 0.58), (0.79, y - 0.70)], dark);
        if which != 3 {
            let cloth = self.tint([0xd8432c, 0x2f8f9a, 0xe0a030][which % 3], 0.05);
            p.quad([(-0.32, y - 0.40), (0.16, y - 0.40), (0.24, y + 0.10), (-0.40, y + 0.10)], cloth);
            p.rect(-0.39, y + 0.03, 0.62, 0.07, self.tint(0xffdc8a, 0.05));
            p.ellipse(-0.08, y - 0.48, 0.26, 0.13, 0.0, self.tint(0xf1e2c4, 0.08));
        }
    }

    // ----- What stands there --------------------------------------------------------

    /// Houses at the foot of the hills, with lit windows in the evening. The roofs can
    /// be flat (0.35 and up is a low roof).
    fn houses(&self, ground: &dyn Fn(f32) -> f32, n: usize, walls: [u32; 3], roofs: [u32; 3], low: f32) {
        let l = &self.light;
        for i in 0..n {
            let k = |m: f32| (i as f32 * m + 0.13).fract();
            let x = if i % 3 == 0 { 0.19 + 0.09 * k(0.618) } else { 0.66 + 0.34 * k(0.618) };
            let up = (ground(x) * (0.10 + 0.62 * k(0.377))).max(0.0);
            let size = 0.36 + 0.16 * k(0.271);
            let pen = self.on(x, up, size);
            let (wall, roof) = (walls[i % 3], roofs[(i / 2) % 3]);
            pen.rect(-0.5, -0.8, 1.0, 1.0, self.tint(wall, 0.42));
            pen.rect(0.18, -0.8, 0.32, 1.0, self.tint(wall, 0.60));
            let peak = -1.28 + low;
            pen.quad([(-0.62, -0.8), (0.62, -0.8), (0.36, peak), (-0.36, peak)], self.tint(roof, 0.38));
            let glass = mix_color(self.tint(0x4c6a7c, 0.3), rgb(0xffd27a), l.lamps);
            for wx in [-0.28, 0.12] {
                pen.rect(wx, -0.55, 0.17, 0.24, glass);
            }
            if l.lamps > 0.3 && i % 2 == 0 {
                self.gleam(pen.point(-0.1, -0.45), size * 1.3, 0.30);
            }
        }
    }

    /// Lamplight, when the lamps are lit.
    fn gleam(&self, at: Vec2, r: f32, bright: f32) {
        art().shine(at, self.s * r, with_alpha(rgb(0xffb85c), bright * self.light.lamps));
    }

    fn firs(&self, ground: &dyn Fn(f32) -> f32, n: usize, snow: f32) {
        for i in 0..n {
            let k = |m: f32| (i as f32 * m + 0.31).fract();
            let x = 0.19 * k(0.618);
            if (x - 0.075).abs() < 0.022 {
                continue;
            }
            let pen = self.on(x, ground(x) - 0.06, 0.45 + 0.35 * k(0.41));
            let dark = mix_color(self.tint(0x2c6652, 0.30), self.tint(0x9fb8cc, 0.0), snow);
            let lit = mix_color(self.tint(0x4f8f66, 0.30), self.tint(0xf4f9ff, 0.0), snow);
            for (y, half) in [(0.0, 0.42), (-0.42, 0.33), (-0.80, 0.22)] {
                pen.triangle([(-half, y), (half, y), (0.0, y - 0.72)], dark);
                pen.triangle([(half * 0.1, y), (half, y), (0.0, y - 0.72)], lit);
            }
        }
    }

    /// Steep green rocks out of the mist, two waterfalls and an old temple.
    fn falls(&self) {
        // Rocks far off, paler and paler.
        for (x, high, wide, far) in [
            (0.045, 3.3, 1.0, 0.72),
            (0.215, 2.3, 0.8, 0.78),
            (0.655, 3.0, 0.9, 0.80),
            (0.745, 4.3, 1.1, 0.74),
            (0.925, 3.8, 1.2, 0.76),
        ] {
            self.rock(x, high, wide, far);
        }
        self.mist(1.0, 0.55, 9);
        for (x, high, wide, far) in [(0.120, 4.6, 1.25, 0.34), (0.695, 2.5, 0.85, 0.42), (0.835, 5.1, 1.55, 0.32)] {
            self.rock(x, high, wide, far);
        }
        self.waterfall(0.128, 3.3, 0.24);
        self.waterfall(0.826, 3.9, 0.32);
        let mid = self.hills(1.0, 7.0);
        self.ground(0.0, 1.0, &mid, self.haze(0.10), self.haze(0.35));
        self.temple(self.on(0.740, mid(0.740).max(0.0) * 0.6, 0.95));
        // Round trees along the shore.
        for i in 0..26 {
            let k = |m: f32| (i as f32 * m + 0.17).fract();
            let x = if i % 3 == 0 { 0.20 * k(0.618) } else { 0.655 + 0.345 * k(0.618) };
            if (x - 0.740).abs() * self.sky.w < 1.25 * self.s {
                continue;
            }
            let r = 0.24 + 0.20 * k(0.37);
            let p = self.on(x, mid(x).max(0.0) * 0.75, 1.0);
            let green = [0x2f7f52, 0x3f9458, 0x5aa85c][(3.0 * k(0.754)) as usize];
            self.tree(p, r, green);
        }
        self.mist(0.25, 0.32, 7);
    }

    /// A tall rock with steep sides and trees on its round top.
    fn rock(&self, x: f32, high: f32, wide: f32, far: f32) {
        let p = self.on(x, 0.0, 1.0);
        let (stone, green) = (self.tint(0xa7a08c, far), self.tint(0x3f8f58, far));
        let own = x * 40.0;
        // Half its width at a height of 0 to 1, a little different on each side.
        let half = |k: f32, side: f32| {
            let round = (1.0 - k.powi(5)).max(0.0).sqrt();
            let rough = 0.07 * (k * 11.0 + own + side).sin() + 0.04 * (k * 27.0 + own * 1.7 + side * 2.0).sin();
            wide * (0.62 + 0.38 * (1.0 - k) + rough) * round
        };
        let n = 30;
        for i in 0..n {
            let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let (ya, yb) = (-high * a, -high * b);
            // Bare stone below, more green towards the top.
            let color = |k: f32| {
                let bare = 0.5 + 0.5 * (k * 17.0 + own).sin();
                mix_color(mix_color(stone, green, 0.35 + 0.35 * bare), green, smoothstep(0.55, 0.95, k))
            };
            // The light comes from the right.
            let (ca, cb) = (color(a), color(b));
            let (dark_a, dark_b) = (darker(ca, 0.74), darker(cb, 0.74));
            let mid = |k: f32| 0.10 * wide * (k * 9.0 + own).sin();
            p.shaded([(-half(a, 0.0), ya), (mid(a), ya), (mid(b), yb), (-half(b, 0.0), yb)], [dark_a, ca, cb, dark_b]);
            let (lit_a, lit_b) = (darker(ca, 1.10), darker(cb, 1.10));
            p.shaded([(mid(a), ya), (half(a, 2.0), ya), (half(b, 2.0), yb), (mid(b), yb)], [ca, lit_a, lit_b, cb]);
        }
        // Trees over the top and on ledges down the sides.
        for i in 0..11 {
            let k = |m: f32| (i as f32 * m + own).fract();
            let (at, side) = if i < 6 {
                (0.93, i as f32 / 2.5 - 1.0)
            } else {
                (0.35 + 0.5 * k(0.618), if i % 2 == 0 { 0.92 } else { -0.92 })
            };
            let r = wide * (0.13 + 0.10 * k(0.37));
            let y = -high * at - if i < 6 { 0.10 * wide * (1.0 - side * side) } else { 0.0 };
            p.ellipse(side * half(at, 1.0), y, r * 1.2, r, 0.0, darker(green, if side < 0.0 { 0.86 } else { 1.04 }));
        }
    }

    /// Water that falls from a height and turns to mist at the foot.
    fn waterfall(&self, x: f32, high: f32, wide: f32) {
        let p = self.on(x, 0.0, 1.0);
        let l = &self.light;
        let white = mix_color(multiply(WHITE, l.ship), l.low, 0.12);
        let spread = |k: f32| wide * (0.5 + 0.35 * k);
        p.shaded(
            [(-spread(0.0), -high), (spread(0.0), -high), (spread(1.0), 0.0), (-spread(1.0), 0.0)],
            [with_alpha(white, 0.95), with_alpha(white, 0.95), with_alpha(white, 0.75), with_alpha(white, 0.75)],
        );
        // Streaks run down it.
        let blue = mix_color(self.tint(0x6fb0c4, 0.2), white, 0.25);
        for i in 0..16 {
            let k = |m: f32| (i as f32 * m + 0.13).fract();
            let fall = (self.t * (0.32 + 0.12 * k(0.37)) + k(0.754)).fract();
            let long = 0.16 + 0.12 * k(0.21);
            let end = (fall + long).min(1.0);
            let across = 1.6 * k(0.618) - 0.8;
            let (x0, x1) = (across * spread(fall), across * spread(end));
            let color = with_alpha(blue, 0.75 * (fall * 6.0).min(1.0));
            p.line(x0, -high * (1.0 - fall), x1, -high * (1.0 - end), 0.035, color);
        }
        // Bushes where it comes over the edge.
        let green = self.tint(0x3f8f58, 0.30);
        for (x, r, lit) in [(-0.85, 0.75, 0.86), (0.80, 0.85, 1.04), (0.0, 0.42, 0.95)] {
            p.ellipse(x * wide, -high - 0.10 * wide, r * wide, 0.60 * r * wide, 0.0, darker(green, lit));
        }
        for i in 0..8 {
            let k = (self.t * 0.30 + i as f32 / 8.0).fract();
            let own = (i as f32 * 0.618).fract() - 0.5;
            let r = self.s * (0.20 + 0.45 * k);
            art().puff(
                p.point(own * (0.8 + 1.4 * k), -0.45 - 0.75 * k),
                r,
                r * 0.75,
                with_alpha(white, 0.55 * (1.0 - k)),
            );
        }
    }

    /// Low mist that drifts along the shore.
    fn mist(&self, up: f32, bright: f32, count: usize) {
        let l = &self.light;
        let color = with_alpha(mix_color(l.low, multiply(WHITE, l.ship), 0.45), bright);
        for i in 0..count {
            let k = |m: f32| (i as f32 * m + 0.29).fract();
            let x = k(0.618) + 0.02 * (self.t * 0.10 + i as f32 * 2.0).sin();
            let at = self.on(x, up * (0.7 + 0.6 * k(0.37)), 1.0).point(0.0, 0.0);
            art().puff(at, self.s * (2.2 + 1.2 * k(0.754)), self.s * (0.42 + 0.2 * k(0.21)), color);
        }
    }

    /// An old temple: steps of stone, a dark door and moss.
    fn temple(&self, p: Pen) {
        let (stone, shade) = (self.tint(0xd8c59a, 0.15), self.tint(0x9a8a70, 0.15));
        let moss = self.tint(0x5f9a56, 0.15);
        for i in 0..5 {
            let (half, y) = (1.20 - 0.20 * i as f32, -0.32 * (i + 1) as f32);
            p.shaded([(-half, y), (half, y), (half, y + 0.33), (-half, y + 0.33)], [shade, stone, stone, shade]);
            p.rect(-half - 0.04, y, 2.0 * half + 0.08, 0.06, darker(stone, 1.06));
            for j in 0..2 {
                let k = ((i * 2 + j) as f32 * 0.618 + 0.2).fract();
                p.rect((2.0 * k - 1.0) * (half - 0.15) - 0.12, y, 0.26 + 0.1 * k, 0.09 + 0.07 * k, moss);
            }
        }
        // The stairs, and the house on top.
        p.quad([(-0.30, 0.0), (0.30, 0.0), (0.20, -1.60), (-0.20, -1.60)], darker(stone, 0.90));
        for i in 0..9 {
            let y = -0.17 * i as f32 - 0.10;
            let half = 0.30 + 0.0625 * y;
            p.rect(-half, y, 2.0 * half, 0.035, shade);
        }
        p.rect(-0.36, -2.10, 0.72, 0.50, stone);
        p.rect(-0.36, -2.10, 0.22, 0.50, shade);
        p.rect(-0.12, -1.98, 0.24, 0.38, mix_color(self.tint(0x3a3026, 0.1), rgb(0xffc870), self.light.lamps));
        p.quad([(-0.46, -2.10), (0.46, -2.10), (0.32, -2.32), (-0.32, -2.32)], darker(stone, 1.05));
        p.rect(-0.16, -2.55, 0.32, 0.24, stone);
        p.rect(0.02, -2.32, 0.30, 0.07, moss);
        self.gleam(p.point(0.0, -1.8), 0.8, 0.4);
    }

    fn palm(&self, p: Pen, bend: f32) {
        let trunk = self.tint(0x8a6444, 0.18);
        let at = |k: f32| (bend * k * k, -1.7 * k);
        let n = 7;
        for i in 0..n {
            let (k0, k1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let ((x0, y0), (x1, y1)) = (at(k0), at(k1));
            let (w0, w1) = (0.085 - 0.04 * k0, 0.085 - 0.04 * k1);
            p.quad(
                [(x0 - w0, y0), (x0 + w0, y0), (x1 + w1, y1), (x1 - w1, y1)],
                darker(trunk, 1.0 - 0.14 * (i % 2) as f32),
            );
        }
        let (x, y) = at(1.0);
        for (i, a) in [-2.95f32, -2.45, -1.95, -1.25, -0.75, -0.2, 0.25, 2.9].into_iter().enumerate() {
            // Fronds that droop, stirring a little.
            let a = a + (self.t * 1.1 + i as f32 * 1.3 + bend * 5.0).sin() * 0.05;
            let green = self.tint(if i % 2 == 0 { 0x2f8a55 } else { 0x53a866 }, 0.12);
            let m = 5;
            let q = |k: f32| (x + a.cos() * 0.95 * k, y + a.sin() * 0.75 * k + 0.62 * k * k);
            for j in 0..m {
                let (k0, k1) = (j as f32 / m as f32, (j + 1) as f32 / m as f32);
                let ((x0, y0), (x1, y1)) = (q(k0), q(k1));
                let wide = |k: f32| 0.13 * (k * PI).sin().max(0.0).powf(0.6) + 0.012;
                p.quad([(x0, y0 - wide(k0)), (x1, y1 - wide(k1)), (x1, y1 + wide(k1)), (x0, y0 + wide(k0))], green);
            }
        }
        for dx in [-0.07, 0.07] {
            p.disc(x + dx, y + 0.07, 0.065, self.tint(0x6b4a30, 0.1));
        }
    }

    fn hut(&self, p: Pen) {
        for x in [-0.45, 0.38] {
            p.rect(x, -0.35, 0.07, 0.55, self.tint(0x6b4a30, 0.25));
        }
        p.rect(-0.5, -0.85, 1.0, 0.55, self.tint(0xc99a62, 0.25));
        p.rect(-0.12, -0.75, 0.26, 0.45, mix_color(self.tint(0x4a3424, 0.2), rgb(0xffd27a), self.light.lamps));
        p.quad([(-0.75, -0.75), (0.75, -0.75), (0.15, -1.45), (-0.15, -1.45)], self.tint(0xb98a4a, 0.22));
        p.quad([(0.0, -0.75), (0.75, -0.75), (0.15, -1.45), (0.0, -1.45)], self.tint(0xd8ac66, 0.22));
        self.gleam(p.point(0.0, -0.5), 0.8, 0.35);
    }

    fn windmill(&self, p: Pen, turn: f32) {
        let (wall, shade) = (self.tint(0xf3e9d6, 0.18), self.tint(0xb9a88f, 0.18));
        p.quad([(-0.42, 0.1), (0.42, 0.1), (0.25, -1.65), (-0.25, -1.65)], wall);
        p.quad([(-0.42, 0.1), (-0.12, 0.1), (-0.08, -1.65), (-0.25, -1.65)], shade);
        p.rect(-0.56, -0.62, 1.12, 0.07, self.tint(0x5c4436, 0.2));
        p.rect(-0.10, -0.32, 0.22, 0.42, self.tint(0x5c4436, 0.2));
        let glass = mix_color(self.tint(0x4c6a7c, 0.2), rgb(0xffd27a), self.light.lamps);
        p.rect(-0.07, -1.1, 0.15, 0.2, glass);
        p.quad([(-0.31, -1.62), (0.31, -1.62), (0.16, -2.02), (-0.16, -2.02)], self.tint(0x8a4a38, 0.18));
        let hub = p.inner(0.0, -1.72, 1.0, self.t * 0.75 + turn);
        for i in 0..4 {
            let b = hub.inner(0.0, 0.0, 1.0, i as f32 * PI / 2.0);
            b.rect(-0.025, -1.45, 0.05, 1.45, self.tint(0x5c4436, 0.1));
            b.rect(0.025, -1.42, 0.24, 1.08, with_alpha(self.tint(0xfff8ea, 0.1), 0.92));
            for y in [-1.15, -0.88, -0.61] {
                b.rect(0.025, y, 0.24, 0.03, self.tint(0x8a7460, 0.1));
            }
        }
        hub.disc(0.0, 0.0, 0.08, self.tint(0x5c4436, 0.1));
    }

    fn dome(&self, p: Pen) {
        let (wall, shade) = (self.tint(0xf3dcb4, 0.22), self.tint(0xb98f6c, 0.22));
        let (gold, dark) = (self.tint(0x3f9aa6, 0.15), self.tint(0x2a6f80, 0.15));
        for x in [-0.95, 0.95] {
            // Slender towers.
            p.rect(x - 0.08, -1.9, 0.16, 2.0, wall);
            p.rect(x - 0.08, -1.9, 0.06, 2.0, shade);
            p.rect(x - 0.12, -1.45, 0.24, 0.06, shade);
            p.triangle([(x - 0.11, -1.9), (x + 0.11, -1.9), (x, -2.35)], gold);
        }
        p.rect(-0.7, -0.75, 1.4, 0.85, wall);
        p.rect(-0.7, -0.75, 0.4, 0.85, shade);
        p.rect(-0.48, -0.95, 0.96, 0.22, wall);
        let n = 32;
        let at = |i: i32| {
            // Round, drawn up to a point.
            let k = -(i as f32 / n as f32 * PI).cos();
            (0.50 * k, -0.95 - 0.62 * (1.0 - k * k).max(0.0).sqrt() - 0.16 * (1.0 - k.abs()).powi(3))
        };
        // Lit from the right, darkest a little way in from the left edge.
        let light = |x: f32| {
            let k = smoothstep(-0.85, 0.65, x / 0.5);
            darker(mix_color(dark, gold, k), 1.0 + 0.16 * k)
        };
        for i in 0..n {
            let ((x0, y0), (x1, y1)) = (at(i), at(i + 1));
            let (c0, c1) = (light(x0), light(x1));
            p.shaded([(x0, y0), (x1, y1), (x1, -0.94), (x0, -0.94)], [c0, c1, c1, c0]);
        }
        p.rect(-0.52, -0.97, 1.04, 0.05, self.tint(0xffd45e, 0.25));
        p.rect(-0.015, -1.98, 0.03, 0.28, self.tint(0xffd45e, 0.0));
        let glass = mix_color(self.tint(0x6b5040, 0.2), rgb(0xffcf73), self.light.lamps);
        for x in [-0.45, 0.0, 0.45] {
            p.rect(x - 0.08, -0.42, 0.16, 0.5, glass);
            p.disc(x, -0.42, 0.08, glass);
        }
        self.gleam(p.point(0.0, -0.3), p.scale / self.s * 1.2, 0.40);
    }

    fn keep(&self, p: Pen) {
        let (wall, shade) = (self.tint(0xb9b3a6, 0.20), self.tint(0x7c7a78, 0.20));
        let glass = mix_color(self.tint(0x3a4450, 0.2), rgb(0xffcf73), self.light.lamps);
        let tower = |x: f32, w: f32, h: f32, roof: bool| {
            p.rect(x - w / 2.0, -h, w, h + 0.2, wall);
            p.rect(x - w / 2.0, -h, w * 0.35, h + 0.2, shade);
            if roof {
                p.triangle([(x - w * 0.68, -h), (x + w * 0.68, -h), (x, -h - w * 1.7)], self.tint(0x4d6484, 0.12));
                p.triangle([(x, -h), (x + w * 0.68, -h), (x, -h - w * 1.7)], self.tint(0x6a86aa, 0.12));
            } else {
                let n = 4;
                for i in 0..n {
                    let step = w * 1.15 / (n as f32 * 2.0 - 1.0);
                    p.rect(x - w * 0.575 + i as f32 * 2.0 * step, -h - 0.16, step, 0.18, wall);
                }
            }
            p.rect(x + w * 0.02, -h * 0.72, 0.09, 0.2, glass);
        };
        tower(0.0, 2.3, 0.85, false);
        tower(-0.55, 0.5, 1.7, true);
        tower(0.35, 0.75, 2.1, false);
        tower(-1.2, 0.45, 1.35, true);
        tower(1.2, 0.45, 1.5, true);
        p.disc(-0.12, -0.25, 0.17, self.tint(0x40362f, 0.1));
        p.rect(-0.29, -0.25, 0.34, 0.45, self.tint(0x40362f, 0.1));
        let f = (self.t * 3.0).sin() * 0.05;
        p.rect(0.335, -2.95, 0.03, 0.8, shade);
        p.triangle([(0.36, -2.95), (0.36, -2.65), (0.85, -2.8 + f)], self.tint(0xe0452a, 0.05));
        self.gleam(p.point(0.0, -0.9), 1.9, 0.35);
    }

    fn cabin(&self, p: Pen) {
        p.rect(-0.55, -0.6, 1.1, 0.75, self.tint(0xa8503c, 0.12));
        p.rect(-0.55, -0.6, 0.3, 0.75, self.tint(0x7d3a2e, 0.12));
        let glass = mix_color(self.tint(0x4c6a7c, 0.2), rgb(0xffd27a), self.light.lamps);
        for x in [-0.15, 0.22] {
            p.rect(x, -0.42, 0.2, 0.22, glass);
        }
        p.rect(0.22, -1.25, 0.15, 0.4, self.tint(0x6a5a58, 0.15));
        p.quad([(-0.72, -0.55), (0.72, -0.55), (0.12, -1.12), (-0.12, -1.12)], self.tint(0xf4f9ff, 0.03));
        for i in 0..4 {
            let k = (self.t * 0.16 + i as f32 / 4.0).fract();
            let at = p.point(0.3 + 0.7 * k * k, -1.3 - 1.1 * k);
            let r = p.scale * (0.12 + 0.30 * k);
            art().puff(at, r, r, with_alpha(self.tint(0xeef2f6, 0.1), 0.5 * (1.0 - k)));
        }
        self.gleam(p.point(0.0, -0.3), 1.2, 0.55);
    }

    fn pagoda(&self, p: Pen) {
        let glass = mix_color(self.tint(0x6b4034, 0.15), rgb(0xffcf73), self.light.lamps);
        for (i, w) in [1.0f32, 0.84, 0.68, 0.52].into_iter().enumerate() {
            let y = -0.62 * i as f32;
            p.rect(-w * 0.42, y - 0.42, w * 0.84, 0.62, self.tint(0xc4442e, 0.15));
            p.rect(-w * 0.14, y - 0.32, w * 0.28, 0.3, glass);
            // Eaves that turn up at the ends.
            let roof = self.tint(0x3d4a56, 0.15);
            p.quad([(-w * 0.75, y - 0.50), (w * 0.75, y - 0.50), (w * 0.36, y - 0.66), (-w * 0.36, y - 0.66)], roof);
            for side in [-1.0, 1.0] {
                p.triangle(
                    [(side * w * 0.6, y - 0.50), (side * w * 0.72, y - 0.53), (side * w * 0.88, y - 0.66)],
                    roof,
                );
            }
        }
        p.rect(-0.025, -3.05, 0.05, 0.6, self.tint(0xffd45e, 0.05));
        self.gleam(p.point(0.0, -1.0), 1.5, 0.30);
    }

    fn cherry(&self, p: Pen) {
        let bark = self.tint(0x5c4038, 0.15);
        p.quad([(-0.09, 0.1), (0.09, 0.1), (0.05, -0.9), (-0.05, -0.9)], bark);
        p.line(0.0, -0.6, 0.35, -1.05, 0.06, bark);
        p.line(0.0, -0.5, -0.35, -0.95, 0.06, bark);
        for (i, (x, y, r)) in
            [(-0.42, -1.05, 0.36), (0.42, -1.1, 0.38), (0.0, -1.35, 0.46), (-0.2, -1.0, 0.32), (0.2, -0.98, 0.32)]
                .into_iter()
                .enumerate()
        {
            p.disc(x, y + 0.04, r, self.tint(0xd98aa6, 0.12));
            p.disc(x + 0.05, y - 0.04, r * 0.82, self.tint(if i % 2 == 0 { 0xf7bccd } else { 0xf2a9bf }, 0.08));
        }
        // Petals on the wind.
        for i in 0..5 {
            let k = (self.t * 0.13 + i as f32 * 0.21).fract();
            let (x, y) = (0.4 + 1.9 * k, -1.2 + 1.2 * k + 0.12 * (k * 14.0 + i as f32).sin());
            p.disc(x, y, 0.035, with_alpha(self.tint(0xf7bccd, 0.0), 1.0 - k));
        }
    }

    /// The red gate, standing in the water.
    fn torii(&self, p: Pen) {
        let (red, dark) = (self.tint(0xe0452a, 0.03), self.tint(0x9c2a1a, 0.03));
        for side in [-1.0f32, 1.0] {
            p.quad([(side * 0.72, 0.1), (side * 0.90, 0.1), (side * 0.76, -1.9), (side * 0.62, -1.9)], red);
            p.quad([(side * 0.72, 0.1), (side * 0.77, 0.1), (side * 0.66, -1.9), (side * 0.62, -1.9)], dark);
            p.rect(side * 0.81 - 0.14, -0.08, 0.28, 0.2, self.tint(0x3a3f46, 0.1));
        }
        p.rect(-0.95, -1.62, 1.9, 0.14, red);
        p.rect(-0.95, -1.51, 1.9, 0.04, dark);
        p.rect(-0.07, -1.95, 0.14, 0.36, dark);
        let n = 12;
        let at = |i: i32, y: f32| {
            let k = -1.0 + 2.0 * i as f32 / n as f32;
            (1.22 * k, y - 0.16 * k * k)
        };
        for i in 0..n {
            p.quad([at(i, -2.02), at(i + 1, -2.02), at(i + 1, -1.88), at(i, -1.88)], red);
            p.quad([at(i, -2.14), at(i + 1, -2.14), at(i + 1, -2.02), at(i, -2.02)], self.tint(0x37414b, 0.05));
        }
    }
}
