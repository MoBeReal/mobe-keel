//! What every screen shares: areas, colours, text in the bundled fonts, small icons, and
//! a pen that draws in turned and scaled coordinates. Much of it comes from MoBe Capsize.

use crate::touch;
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x <= self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }

    pub fn centre(&self) -> Vec2 {
        vec2(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// The same area, `d` larger on every side.
    pub fn grown(&self, d: f32) -> Area {
        Area { x: self.x - d, y: self.y - d, w: self.w + 2.0 * d, h: self.h + 2.0 * d }
    }
}

// ----- Colours -------------------------------------------------------------------

/// A colour written as 0xRRGGBB.
pub const fn rgb(hex: u32) -> Color {
    Color {
        r: ((hex >> 16) & 255) as f32 / 255.0,
        g: ((hex >> 8) & 255) as f32 / 255.0,
        b: (hex & 255) as f32 / 255.0,
        a: 1.0,
    }
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

/// Both colours multiplied, as when coloured light falls on something.
pub fn multiply(a: Color, b: Color) -> Color {
    Color::new(a.r * b.r, a.g * b.g, a.b * b.b, a.a)
}

pub fn mix_color(a: Color, b: Color, t: f32) -> Color {
    Color::new(mix(a.r, b.r, t), mix(a.g, b.g, t), mix(a.b, b.b, t), mix(a.a, b.a, t))
}

/// The colour made darker (below 1) or lighter (above 1).
pub fn darker(c: Color, k: f32) -> Color {
    Color::new((c.r * k).min(1.0), (c.g * k).min(1.0), (c.b * k).min(1.0), c.a)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub const TEXT_LIGHT: Color = Color { r: 0.95, g: 0.97, b: 0.94, a: 1.0 };
pub const TEXT_SOFT: Color = Color { r: 0.72, g: 0.80, b: 0.76, a: 1.0 };
pub const HIGHLIGHT: Color = Color { r: 1.00, g: 0.84, b: 0.20, a: 1.0 };
pub const DIM_SCREEN: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 0.45 };
pub const CORAL: Color = rgb(0xff5a36);
pub const CORAL_HOVER: Color = rgb(0xff7a5b);
pub const CORAL_INK: Color = rgb(0x2a0a02);
pub const BRASS: Color = rgb(0xc9a25a);
/// The deep teal behind the gauge and the quay.
pub const INK: Color = rgb(0x06303d);

// The "Sea" colours of MoBe Capsize.
pub const HEADER: Color = Color { r: 0.026, g: 0.177, b: 0.218, a: 1.0 };
pub const PANEL: Color = Color { r: 0.0225, g: 0.153, b: 0.189, a: 1.0 };
pub const SLOT: Color = Color { r: 0.038, g: 0.258, b: 0.319, a: 1.0 };
pub const BUTTON: Color = Color { r: 0.093, g: 0.399, b: 0.484, a: 1.0 };
pub const BUTTON_HOVER: Color = Color { r: 0.159, g: 0.498, b: 0.591, a: 1.0 };
pub const BUTTON_ON: Color = rgb(0x9a6818);

// ----- Sizes and text ------------------------------------------------------------

pub const BUTTON_LABEL_SIZE: f32 = 17.0;

/// Round a position to the nearest whole pixel of the screen. Drawing positions are in
/// window units, which on a scaled display (125%, 150%...) are more than one pixel.
pub fn snap(v: f32) -> f32 {
    let d = screen_dpi_scale();
    (v * d).round() / d
}

/// Sizes for this frame's window, and text.
#[derive(Clone)]
pub struct Ui<'a> {
    /// How much to enlarge fixed-size things: larger with the Large text setting, but
    /// never more than the window fits.
    pub u: f32,
    pub header_h: f32,
    font: &'a Font,
    /// For the arrows, which the other font doesn't have.
    signs: &'a Font,
    title: &'a Font,
}

impl<'a> Ui<'a> {
    pub fn new(font: &'a Font, signs: &'a Font, title: &'a Font, large: bool) -> Ui<'a> {
        let wanted: f32 = if large { 1.2 } else { 1.0 };
        if touch::on() {
            return Ui::for_fingers(font, signs, title, wanted);
        }
        // In a window larger than the usual one everything grows too, though less than the
        // window does. In steps, so that few sizes of letters have to be made.
        let room = (screen_width() / 1100.0).min(screen_height() / 820.0);
        let wanted = wanted * ((1.0 + 0.75 * (room - 1.0)).clamp(1.0, 2.2) * 20.0).round() / 20.0;
        // The header, and the tallest panel under it, must fit.
        let u = wanted.min(screen_width() / 760.0).min(screen_height() / 640.0).max(0.6);
        Ui { u, header_h: 48.0 * u, font, signs, title }
    }

    /// On a phone or tablet, things have the size of a finger however fine the screen is.
    fn for_fingers(font: &'a Font, signs: &'a Font, title: &'a Font, wanted: f32) -> Ui<'a> {
        let (d, sw, sh) = (touch::density(), screen_width(), screen_height());
        // Somewhat larger on a tablet, which is held further away.
        let room = (sw.min(sh) / d / 600.0).clamp(1.0, 1.35);
        let wide = if sh > sw { 344.0 } else { 760.0 };
        let u = (wanted * d * room).min(sw / wide).min(sh / 600.0).max(0.6);
        Ui { u, header_h: 48.0 * u, font, signs, title }
    }

    /// The same with everything smaller or larger, except the header.
    pub fn scaled(&self, k: f32) -> Ui<'a> {
        Ui { u: self.u * k, ..self.clone() }
    }

    fn font_for(&self, text: &str) -> &Font {
        if text.is_ascii() {
            self.font
        } else {
            self.signs
        }
    }

    pub fn text_size(&self, text: &str, size: f32) -> TextDimensions {
        measure_text(text, Some(self.font_for(text)), size.round().max(1.0) as u16, 1.0)
    }

    fn write(&self, font: &Font, text: &str, x: f32, y: f32, size: f32, color: Color) {
        // Glyphs placed on whole pixels stay crisp.
        let font_size = size.round().max(1.0) as u16;
        draw_text_ex(text, snap(x), snap(y), TextParams { font: Some(font), font_size, color, ..Default::default() });
    }

    /// Text with its baseline at y.
    pub fn text(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        self.write(self.font_for(text), text, x, y, size, color);
    }

    /// Text with its middle at height cy, whatever its letters.
    pub fn text_mid(&self, text: &str, x: f32, cy: f32, size: f32, color: Color) {
        self.text(text, x, cy + size * 0.36, size, color);
    }

    /// The same, ending at x.
    pub fn text_right(&self, text: &str, x: f32, cy: f32, size: f32, color: Color) {
        self.text_mid(text, x - self.text_size(text, size).width, cy, size, color);
    }

    /// Text with its centre at (cx, cy).
    pub fn text_centered(&self, text: &str, cx: f32, cy: f32, size: f32, color: Color) {
        self.text_mid(text, cx - self.text_size(text, size).width / 2.0, cy, size, color);
    }

    /// The size at which text fits in a width.
    pub fn size_to_fit(&self, text: &str, room: f32, size: f32) -> f32 {
        let w = self.text_size(text, size).width;
        if w > room && w > 0.0 {
            (size * room / w).floor()
        } else {
            size
        }
    }

    /// Text centred in an area, shrunk if it doesn't fit.
    pub fn text_fit(&self, text: &str, area: &Area, size: f32, color: Color) {
        let size = self.size_to_fit(text, area.w - 12.0 * self.u, size);
        let c = area.centre();
        self.text_centered(text, c.x, c.y, size, color);
    }

    /// Big round lettering, centred, for titles.
    pub fn title(&self, text: &str, cx: f32, cy: f32, size: f32, color: Color) {
        let w = measure_text(text, Some(self.title), size.round().max(1.0) as u16, 1.0).width;
        self.write(self.title, text, cx - w / 2.0, cy + size * 0.35, size, color);
    }

    /// Words wrapped into lines no wider than `room`.
    pub fn wrap(&self, text: &str, room: f32, size: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if self.text_size(&longer, size).width > room && !line.is_empty() {
                lines.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = longer;
            }
        }
        lines.push(line);
        lines
    }
}

// ----- Shapes --------------------------------------------------------------------

/// A filled rounded rectangle whose parts don't overlap, so it can be see-through
/// (for shadows) without darker patches where the pieces meet.
pub fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    draw_rectangle(x + r, y, w - 2.0 * r, h, color);
    draw_rectangle(x, y + r, r, h - 2.0 * r, color);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, color);
    let steps = 8;
    for (ccx, ccy, start) in
        [(x + r, y + r, PI), (x + w - r, y + r, 1.5 * PI), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 0.5 * PI)]
    {
        for i in 0..steps {
            let a0 = start + 0.5 * PI * i as f32 / steps as f32;
            let a1 = start + 0.5 * PI * (i + 1) as f32 / steps as f32;
            draw_triangle(
                vec2(ccx, ccy),
                vec2(ccx + r * a0.cos(), ccy + r * a0.sin()),
                vec2(ccx + r * a1.cos(), ccy + r * a1.sin()),
                color,
            );
        }
    }
}

/// A rounded rectangle with one colour at the top and another at the bottom.
pub fn gradient_rect(a: &Area, r: f32, top: Color, bottom: Color) {
    let r = r.min(a.w / 2.0).min(a.h / 2.0).max(0.0);
    let steps = 8;
    let mut vertices = Vec::with_capacity(4 * (steps + 1) + 1);
    let mut add = |x: f32, y: f32| {
        let k = if a.h > 0.0 { ((y - a.y) / a.h).clamp(0.0, 1.0) } else { 0.0 };
        vertices.push(Vertex::new(x, y, 0.0, 0.0, 0.0, mix_color(top, bottom, k)));
    };
    add(a.x + a.w / 2.0, a.y + a.h / 2.0);
    let (l, t, rt, b) = (a.x + r, a.y + r, a.x + a.w - r, a.y + a.h - r);
    for (cx, cy, start) in [(l, t, PI), (rt, t, 1.5 * PI), (rt, b, 0.0), (l, b, 0.5 * PI)] {
        for i in 0..=steps {
            let k = start + 0.5 * PI * i as f32 / steps as f32;
            add(cx + r * k.cos(), cy + r * k.sin());
        }
    }
    let n = vertices.len() as u16 - 1;
    let indices = (0..n).flat_map(|i| [0, 1 + i, 1 + (i + 1) % n]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// A soft shadow under a rounded rectangle.
fn soft_shadow(a: &Area, r: f32, u: f32, dark: f32) {
    for i in 0..5 {
        let d = (i as f32 * 1.7 - 1.0) * u;
        let b = Area { y: a.y + 3.0 * u, ..*a }.grown(d);
        gradient_rect(&b, r + d, with_alpha(BLACK, dark / 5.0), with_alpha(BLACK, dark / 5.0));
    }
}

/// A plate for reading things on: dark glass with a brass rim.
pub fn plate(a: &Area, r: f32, u: f32, color: Color) {
    soft_shadow(a, r, u, 0.45);
    let rim = with_alpha(BRASS, 0.75 * color.a);
    gradient_rect(a, r, darker(rim, 1.15), darker(rim, 0.55));
    let inner = a.grown(-1.5 * u);
    let solid = Color { a: 1.0, ..color };
    gradient_rect(&inner, r - 1.5 * u, darker(solid, 1.45), darker(solid, 0.85));
}

/// Something to press: raised, and lit from above.
pub fn key(a: &Area, r: f32, u: f32, color: Color) {
    let foot = Area { y: a.y + 1.5 * u, ..*a };
    gradient_rect(&foot.grown(0.8 * u), r + 0.8 * u, with_alpha(BLACK, 0.28), with_alpha(BLACK, 0.40));
    gradient_rect(&foot, r, darker(color, 0.55), darker(color, 0.55));
    let face = Area { h: a.h - 1.5 * u, ..*a };
    gradient_rect(&face, r, darker(mix_color(color, WHITE, 0.24), 1.0), darker(color, 0.92));
    let inner = Area { x: face.x + u, y: face.y + 1.2 * u, w: face.w - 2.0 * u, h: face.h - 1.2 * u };
    gradient_rect(&inner, r - u, darker(mix_color(color, WHITE, 0.10), 1.0), darker(color, 0.90));
}

/// A groove that something sits in.
pub fn groove(a: &Area, r: f32, u: f32, color: Color) {
    let lip = Area { h: a.h + 1.2 * u, ..*a };
    gradient_rect(&lip, r, with_alpha(WHITE, 0.0), with_alpha(WHITE, 0.22));
    gradient_rect(a, r, darker(color, 0.55), darker(color, 1.05));
}

/// The outline of a rounded rectangle, just outside the area.
pub fn ring(a: &Area, r: f32, thick: f32, color: Color) {
    let steps = 8;
    let mut last: Option<Vec2> = None;
    let mut first = Vec2::ZERO;
    let corners = [
        (a.x + a.w - r, a.y + a.h - r, 0.0),
        (a.x + r, a.y + a.h - r, 0.5 * PI),
        (a.x + r, a.y + r, PI),
        (a.x + a.w - r, a.y + r, 1.5 * PI),
    ];
    for (cx, cy, start) in corners {
        for i in 0..=steps {
            let t = start + 0.5 * PI * i as f32 / steps as f32;
            let p = vec2(cx + r * t.cos(), cy + r * t.sin());
            match last {
                Some(q) => draw_line(q.x, q.y, p.x, p.y, thick, color),
                None => first = p,
            }
            last = Some(p);
        }
    }
    if let Some(q) = last {
        draw_line(q.x, q.y, first.x, first.y, thick, color);
    }
}

/// A smooth circle at any size.
pub fn disc(x: f32, y: f32, r: f32, color: Color) {
    let sides = (r * 1.6).clamp(12.0, 96.0) as u8;
    draw_poly(x, y, sides, r, 0.0, color);
}

/// Draws in its own coordinates, which can be moved, scaled and turned.
#[derive(Clone, Copy)]
pub struct Pen {
    at: Vec2,
    x: Vec2, // where one unit across goes
    y: Vec2, // where one unit down goes
    pub scale: f32,
}

impl Pen {
    pub fn new(at: Vec2, scale: f32, angle: f32) -> Pen {
        let (s, c) = angle.sin_cos();
        Pen { at, x: vec2(c, s) * scale, y: vec2(-s, c) * scale, scale }
    }

    pub fn point(&self, x: f32, y: f32) -> Vec2 {
        self.at + self.x * x + self.y * y
    }

    /// A pen with its origin at (x, y), turned and scaled further.
    pub fn inner(&self, x: f32, y: f32, scale: f32, angle: f32) -> Pen {
        let (s, c) = angle.sin_cos();
        Pen {
            at: self.point(x, y),
            x: (self.x * c + self.y * s) * scale,
            y: (self.y * c - self.x * s) * scale,
            scale: self.scale * scale,
        }
    }

    /// The same directions, with the origin moved to (x, y).
    pub fn moved(&self, x: f32, y: f32) -> Pen {
        Pen { at: self.point(x, y), ..*self }
    }

    /// Mirrored, left for right.
    pub fn flipped(&self) -> Pen {
        Pen { x: -self.x, ..*self }
    }

    pub fn quad(&self, p: [(f32, f32); 4], color: Color) {
        let [a, b, c, d] = p.map(|(x, y)| self.point(x, y));
        draw_triangle(a, b, c, color);
        draw_triangle(a, c, d, color);
    }

    pub fn triangle(&self, p: [(f32, f32); 3], color: Color) {
        let [a, b, c] = p.map(|(x, y)| self.point(x, y));
        draw_triangle(a, b, c, color);
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        self.quad([(x, y), (x + w, y), (x + w, y + h), (x, y + h)], color);
    }

    /// A four-pointed star.
    pub fn spark(&self, r: f32, color: Color) {
        for (x, y) in [(r, 0.0), (0.0, r), (-r, 0.0), (0.0, -r)] {
            let n = 0.13;
            self.triangle([(x, y), (-y * n, x * n), (y * n, -x * n)], color);
        }
    }

    pub fn line(&self, x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, color: Color) {
        let (a, b) = (self.point(x0, y0), self.point(x1, y1));
        draw_line(a.x, a.y, b.x, b.y, thick * self.scale, color);
    }

    pub fn disc(&self, x: f32, y: f32, r: f32, color: Color) {
        let p = self.point(x, y);
        disc(p.x, p.y, r * self.scale, color);
    }

    pub fn ellipse(&self, x: f32, y: f32, rx: f32, ry: f32, angle: f32, color: Color) {
        let pen = self.inner(x, y, 1.0, angle);
        let n = 18;
        let at = |i: usize| {
            let t = i as f32 / n as f32 * 2.0 * PI;
            (rx * t.cos(), ry * t.sin())
        };
        for i in 0..n {
            pen.triangle([(0.0, 0.0), at(i), at(i + 1)], color);
        }
    }
}

// ----- Icons for the buttons -----------------------------------------------------

/// A pair of music notes, struck through when off.
pub fn draw_music_note(area: &Area, on: bool, u: f32) {
    let (cx, cy) = (area.x + area.w / 2.0, area.y + area.h / 2.0);
    let c = TEXT_LIGHT;
    draw_circle(cx - 5.0 * u, cy + 5.0 * u, 3.0 * u, c);
    draw_circle(cx + 5.0 * u, cy + 3.0 * u, 3.0 * u, c);
    draw_line(cx - 2.2 * u, cy + 5.0 * u, cx - 2.2 * u, cy - 7.0 * u, 1.6 * u, c);
    draw_line(cx + 7.8 * u, cy + 3.0 * u, cx + 7.8 * u, cy - 9.0 * u, 1.6 * u, c);
    draw_line(cx - 2.2 * u, cy - 7.0 * u, cx + 7.8 * u, cy - 9.0 * u, 3.0 * u, c);
    if !on {
        draw_line(cx - 11.0 * u, cy + 10.0 * u, cx + 11.0 * u, cy - 11.0 * u, 2.2 * u, c);
    }
}

/// A speaker: with sound waves when on, crossed out when off.
pub fn draw_speaker(area: &Area, on: bool, u: f32) {
    let (cx, cy) = (area.x + area.w / 2.0 - 3.0 * u, area.y + area.h / 2.0);
    let c = TEXT_LIGHT;
    draw_rectangle(cx - 8.0 * u, cy - 3.5 * u, 5.0 * u, 7.0 * u, c);
    draw_triangle(
        vec2(cx - 4.0 * u, cy - 3.5 * u),
        vec2(cx + 2.0 * u, cy - 8.0 * u),
        vec2(cx + 2.0 * u, cy + 8.0 * u),
        c,
    );
    draw_triangle(
        vec2(cx - 4.0 * u, cy - 3.5 * u),
        vec2(cx - 4.0 * u, cy + 3.5 * u),
        vec2(cx + 2.0 * u, cy + 8.0 * u),
        c,
    );
    if on {
        for radius in [5.0 * u, 9.0 * u] {
            let steps = 6;
            for i in 0..steps {
                let a0 = -0.8 + 1.6 * i as f32 / steps as f32;
                let a1 = -0.8 + 1.6 * (i + 1) as f32 / steps as f32;
                let (x0, y0) = (cx + 3.0 * u + radius * a0.cos(), cy + radius * a0.sin());
                let (x1, y1) = (cx + 3.0 * u + radius * a1.cos(), cy + radius * a1.sin());
                draw_line(x0, y0, x1, y1, 1.8 * u, c);
            }
        }
    } else {
        draw_line(cx + 5.0 * u, cy - 4.0 * u, cx + 12.0 * u, cy + 4.0 * u, 2.0 * u, c);
        draw_line(cx + 5.0 * u, cy + 4.0 * u, cx + 12.0 * u, cy - 4.0 * u, 2.0 * u, c);
    }
}

/// A gear, for the Settings button (`hole` is the button's colour).
pub fn draw_gear(area: &Area, u: f32, hole: Color) {
    let (cx, cy) = (area.x + area.w / 2.0, area.y + area.h / 2.0);
    let c = TEXT_LIGHT;
    for i in 0..8 {
        let a = i as f32 * PI / 4.0;
        let (s, co) = a.sin_cos();
        draw_line(cx + co * 5.0 * u, cy + s * 5.0 * u, cx + co * 10.0 * u, cy + s * 10.0 * u, 3.6 * u, c);
    }
    draw_circle(cx, cy, 7.0 * u, c);
    draw_circle(cx, cy, 3.0 * u, hole);
}

/// A wave: rolling when motion is on, flat and struck through when it's off.
pub fn draw_wave(area: &Area, on: bool, u: f32) {
    let (cx, cy) = (area.x + area.w / 2.0, area.y + area.h / 2.0);
    let c = TEXT_LIGHT;
    for row in [-3.5, 3.5] {
        let n = 16;
        let at = |i: i32| {
            let x = -11.0 + 22.0 * i as f32 / n as f32;
            let y = if on { (x * 0.57).sin() * 2.6 } else { 0.0 };
            vec2(cx + x * u, cy + (row + y) * u)
        };
        for i in 0..n {
            let (p, q) = (at(i), at(i + 1));
            draw_line(p.x, p.y, q.x, q.y, 2.0 * u, c);
        }
    }
    if !on {
        draw_line(cx - 9.0 * u, cy + 10.0 * u, cx + 9.0 * u, cy - 10.0 * u, 2.2 * u, c);
    }
}
