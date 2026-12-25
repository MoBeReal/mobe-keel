//! The ship's cat. It sits on the rail, minds how she leans, and never gets wet.

use crate::ui::{multiply, rgb, with_alpha, Pen};
use macroquad::prelude::*;
use std::f32::consts::PI;

const COAT: Color = rgb(0xfff4e2);
const PATCH: Color = rgb(0xe08a3c);
const INK: Color = rgb(0x3a2a22);
const COLLAR: Color = rgb(0x1f9aa8);
const NOSE: Color = rgb(0xe88f8a);
const EYE: Color = rgb(0x9fd06a);

/// What the cat makes of the lean.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    /// Level for a good while: curled up.
    Asleep,
    /// Level: eyes shut, purring.
    Content,
    Watching,
    /// Up on all fours, tail like a brush.
    Alarmed,
}

impl Mood {
    /// `lean` is 1 where the red begins.
    pub fn at(lean: f32) -> Mood {
        match lean.abs() {
            l if l < 0.2 => Mood::Content,
            l if l < 0.8 => Mood::Watching,
            _ => Mood::Alarmed,
        }
    }
}

/// Where the head is, from the feet.
fn head(mood: Mood) -> (f32, f32) {
    match mood {
        Mood::Alarmed => (0.52, -0.86),
        Mood::Asleep => (0.26, -0.25),
        _ => (0.14, -1.00),
    }
}

/// The whole outline, `grow` larger, in one colour: once in ink, and once more as the coat.
fn shape(p: &Pen, mood: Mood, t: f32, grow: f32, c: Color) {
    let (hx, hy) = head(mood);
    let g = grow;
    if mood == Mood::Asleep {
        // Round as a loaf, breathing slowly.
        let breath = 0.012 * (t * 1.1).sin();
        p.ellipse(-0.06, -0.27, 0.44 + g, 0.27 + breath + g, 0.0, c);
    }
    // The tail, as a row of discs from the back.
    let n = 14;
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let (x, y, r) = if mood == Mood::Alarmed {
            let shake = (t * 16.0 + k * 2.0).sin() * 0.02 * k;
            (-0.50 - 0.16 * (k * PI).sin() + shake, -0.52 - 0.72 * k, 0.07 + 0.07 * (k * PI).sin())
        } else if mood == Mood::Asleep {
            // Round the front, up to the nose.
            (-0.46 + 0.66 * k, -0.17 + 0.11 * (k * PI).sin(), 0.075)
        } else {
            // It hangs down over the rail, and its tip swings.
            let swing = (t * 2.2).sin() * 0.16 * k * k;
            (-0.30 - 0.22 * (k * 1.7).sin() + swing, -0.12 + 0.85 * k * k, 0.075 - 0.02 * k)
        };
        p.disc(x, y, r + g, c);
    }
    if mood == Mood::Alarmed {
        for x in [-0.44, -0.28, 0.24, 0.40] {
            p.line(x, -0.45, x + 0.02, -0.04, 0.13 + 2.0 * g, c);
            p.disc(x + 0.04, -0.06, 0.075 + g, c);
        }
        // The back is arched.
        p.ellipse(-0.02, -0.58, 0.50 + g, 0.24 + g, 0.0, c);
        p.ellipse(-0.04, -0.72, 0.30 + g, 0.20 + g, 0.0, c);
        p.line(0.34, -0.62, hx - 0.05, hy + 0.06, 0.26 + 2.0 * g, c);
    } else if mood != Mood::Asleep {
        p.ellipse(-0.10, -0.29, 0.33 + g, 0.29 + g, 0.0, c);
        p.ellipse(0.06, -0.48, 0.23 + g, 0.42 + g, 0.0, c);
        for x in [0.08, 0.22] {
            p.disc(x, -0.06, 0.085 + g, c);
        }
    }
    p.ellipse(hx, hy, 0.29 + g, 0.245 + g, 0.0, c);
    for side in [-1.0f32, 1.0] {
        // The ears lie flat in alarm.
        let (tip, up) = if mood == Mood::Alarmed { (0.38, 0.22) } else { (0.23, 0.42) };
        let x = |a: f32| hx + side * a;
        let e = 1.6 * g;
        p.triangle([(x(0.27 + e), hy - 0.08 + g), (x(0.02 - g), hy - 0.19 - g), (x(tip + g), hy - up - e)], c);
    }
}

/// The cat, with the pen at its feet. `t` is the time, for its tail and its eyes.
pub fn draw_cat(p: &Pen, mood: Mood, t: f32, tint: Color) {
    let c = |c: Color| multiply(c, tint);
    let (hx, hy) = head(mood);
    shape(p, mood, t, 0.045, c(INK));
    shape(p, mood, t, 0.0, c(COAT));
    // Ginger patches: the back, one ear and round one eye.
    if mood == Mood::Alarmed {
        p.ellipse(-0.12, -0.74, 0.26, 0.15, 0.0, c(PATCH));
    } else if mood == Mood::Asleep {
        p.ellipse(-0.20, -0.36, 0.21, 0.13, -0.25, c(PATCH));
        // The tail again, over the body: its upper edge.
        for i in 0..10 {
            let at = |i: i32| {
                let k = i as f32 / 10.0;
                (-0.46 + 0.66 * k, -0.25 + 0.11 * (k * PI).sin())
            };
            let (a, b) = (at(i), at(i + 1));
            p.line(a.0, a.1, b.0, b.1, 0.028, with_alpha(c(INK), 0.55));
        }
    } else {
        p.ellipse(-0.20, -0.34, 0.19, 0.19, 0.0, c(PATCH));
        // The line between the front legs.
        p.line(0.15, -0.26, 0.15, -0.03, 0.03, with_alpha(c(INK), 0.55));
    }
    p.ellipse(hx - 0.13, hy - 0.10, 0.14, 0.12, 0.0, c(PATCH));
    let (tip, up) = if mood == Mood::Alarmed { (0.35, 0.20) } else { (0.22, 0.37) };
    p.triangle([(hx - 0.25, hy - 0.09), (hx - 0.05, hy - 0.18), (hx - tip, hy - up)], c(PATCH));
    if mood != Mood::Alarmed {
        p.triangle([(hx + 0.21, hy - 0.16), (hx + 0.11, hy - 0.20), (hx + 0.205, hy - 0.32)], c(NOSE));
        if mood != Mood::Asleep {
            p.line(hx - 0.17, hy + 0.235, hx + 0.13, hy + 0.255, 0.075, c(COLLAR));
            p.disc(hx - 0.01, hy + 0.29, 0.05, c(rgb(0xffd84d)));
        }
    }
    // The face: shut eyes are two small arcs.
    let blink = mood == Mood::Watching && (t * 0.31).fract() < 0.03;
    for x in [hx - 0.10, hx + 0.12] {
        let y = hy - 0.02;
        if matches!(mood, Mood::Content | Mood::Asleep) || blink {
            p.line(x - 0.055, y, x, y + 0.035, 0.032, c(INK));
            p.line(x, y + 0.035, x + 0.055, y, 0.032, c(INK));
        } else {
            let (r, pupil) = if mood == Mood::Alarmed { (0.085, 0.03) } else { (0.062, 0.042) };
            p.disc(x, y, r + 0.018, c(INK));
            p.disc(x, y, r, c(if mood == Mood::Alarmed { rgb(0xf4f7c8) } else { EYE }));
            p.disc(x + 0.012, y, pupil, c(INK));
        }
    }
    p.triangle([(hx - 0.025, hy + 0.06), (hx + 0.045, hy + 0.06), (hx + 0.01, hy + 0.10)], c(NOSE));
    for side in [-1.0f32, 1.0] {
        for k in [0.0, 1.0] {
            let x = hx + side * 0.13;
            p.line(x, hy + 0.09 + 0.02 * k, x + side * 0.24, hy + 0.05 + 0.09 * k, 0.014, with_alpha(c(INK), 0.6));
        }
    }
}

/// Two letters that rise from a sleeping cat.
pub fn draw_snores(p: &Pen, t: f32) {
    for i in 0..2 {
        let k = (t * 0.16 + i as f32 * 0.5).fract();
        let (x, y, r) = (0.42 + 0.10 * (k * 7.0).sin() + 0.2 * k, -0.62 - 0.95 * k, 0.07 + 0.06 * k);
        for (wide, c) in [(0.095, with_alpha(INK, 0.75)), (0.045, WHITE)] {
            let c = with_alpha(c, c.a * (k * PI).sin());
            p.line(x - r, y - r, x + r, y - r, wide, c);
            p.line(x + r, y - r, x - r, y + r, wide, c);
            p.line(x - r, y + r, x + r, y + r, wide, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cat_wakes_up_before_the_red() {
        assert_eq!(Mood::at(0.0), Mood::Content);
        assert_eq!(Mood::at(-0.5), Mood::Watching);
        assert_eq!(Mood::at(0.9), Mood::Alarmed);
    }
}
