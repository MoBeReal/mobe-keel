//! What every screen shares: areas, colours, text in the bundled fonts, small icons, and
//! a pen that draws in turned and scaled coordinates. Much of it comes from MoBe Capsize.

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
/// The deep teal behind the gauge and the quay.
pub const INK: Color = rgb(0x06303d);

// The "Sea" colours of MoBe Capsize.
pub const HEADER: Color = Color { r: 0.026, g: 0.177, b: 0.218, a: 1.0 };
pub const PANEL: Color = Color { r: 0.0225, g: 0.153, b: 0.189, a: 1.0 };
pub const SLOT: Color = Color { r: 0.038, g: 0.258, b: 0.319, a: 1.0 };
pub const BUTTON: Color = Color { r: 0.093, g: 0.399, b: 0.484, a: 1.0 };
pub const BUTTON_HOVER: Color = Color { r: 0.159, g: 0.498, b: 0.591, a: 1.0 };
pub const BUTTON_ON: Color = Color { r: 0.573, g: 0.615, b: 0.299, a: 1.0 };

// ----- Sizes and text ------------------------------------------------------------

pub const BUTTON_LABEL_SIZE: f32 = 17.0;

/// Round a position to the nearest whole pixel of the screen. Drawing positions are in
/// window units, which on a scaled display (125%, 150%...) are more than one pixel.
pub fn snap(v: f32) -> f32 {
    let d = screen_dpi_scale();
    (v * d).round() / d
}

/// Sizes for this frame's window, and text.
pub struct Ui<'a> {
    /// How much to enlarge fixed-size things: larger with the Large text setting, but
    /// never more than the window fits.
    pub u: f32,
    pub header_h: f32,
    font: &'a Font,
    title: &'a Font,
}

impl<'a> Ui<'a> {
    pub fn new(font: &'a Font, title: &'a Font, large: bool) -> Ui<'a> {
        let wanted: f32 = if large { 1.2 } else { 1.0 };
        // The header, and the tallest panel under it, must fit.
        let u = wanted.min(screen_width() / 760.0).min(screen_height() / 640.0).max(0.6);
        Ui { u, header_h: 48.0 * u, font, title }
    }

    pub fn text_size(&self, text: &str, size: f32) -> TextDimensions {
        measure_text(text, Some(self.font), size.round().max(1.0) as u16, 1.0)
    }

    fn write(&self, font: &Font, text: &str, x: f32, y: f32, size: f32, color: Color) {
        // Glyphs placed on whole pixels stay crisp.
        let font_size = size.round().max(1.0) as u16;
        draw_text_ex(text, snap(x), snap(y), TextParams { font: Some(font), font_size, color, ..Default::default() });
    }

    /// Text with its baseline at y.
    pub fn text(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        self.write(self.font, text, x, y, size, color);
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
