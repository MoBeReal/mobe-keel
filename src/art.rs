//! The surfaces of things: tea sacks, timber, iron, the ship's planks and paint, soft
//! shadows and light. All of them are worked out here from noise and light, once, when
//! the game starts, so there are no picture files.

use crate::ui::*;
use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, FilterMode, MipmapFilterMode, PipelineParams, TextureWrap,
};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;
use mobe_keel::engine::Good;
use std::cell::OnceCell;
use std::f32::consts::PI;

/// Pixels across one square of cargo, and the border that keeps neighbours in the atlas
/// from showing at small sizes.
const TILE: usize = 104;
const EDGE: usize = 12;
const CELL: usize = TILE + 2 * EDGE;
const ACROSS: usize = 16;

pub struct Art {
    /// Squares of cargo, for every way a square can join its neighbours.
    crates: Texture2D,
    /// Where each set of neighbours is in the atlas.
    places: Vec<u8>,
    kinds: usize,
    /// Planks running across, light, to be tinted. Repeats both ways.
    pub planks: Texture2D,
    /// Painted plates, nearly white, to be tinted. Repeats both ways.
    pub paint: Texture2D,
    /// A soft round spot.
    pub glow: Texture2D,
    /// A soft square, for shadows: the solid part is the middle half.
    pub shadow: Texture2D,
    /// Drawing that adds light.
    pub light: Option<Material>,
}

thread_local! {
    static ART: OnceCell<&'static Art> = const { OnceCell::new() };
}

/// Everything above, made on first use. Needs the window to be open.
pub fn art() -> &'static Art {
    ART.with(|a| *a.get_or_init(|| Box::leak(Box::new(Art::new()))))
}

// ----- Neighbours ------------------------------------------------------------------

/// Which of the eight squares around one are the same crate, one bit each.
pub type Joins = u8;
const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const UP: u8 = 4;
const DOWN: u8 = 8;
const CORNERS: [(u8, u8, u8); 4] = [(16, LEFT, UP), (32, RIGHT, UP), (64, RIGHT, DOWN), (128, LEFT, DOWN)];

/// A corner only matters if both squares beside it are there.
fn tidy(j: Joins) -> Joins {
    CORNERS.iter().fold(j, |j, &(bit, a, b)| if j & a != 0 && j & b != 0 { j } else { j & !bit })
}

pub fn joins(has: impl Fn(i32, i32) -> bool, x: i32, y: i32) -> Joins {
    let around = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (1, 1), (-1, 1)];
    tidy(around.iter().enumerate().fold(0, |j, (i, (a, b))| j | (has(x + a, y + b) as u8) << i))
}

// ----- Noise and shape ---------------------------------------------------------------

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed;
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smooth noise from 0 to 1 that repeats every (px, py).
fn noise(x: f32, y: f32, px: i32, py: i32, seed: u32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (smooth(0.0, 1.0, x - x.floor()), smooth(0.0, 1.0, y - y.floor()));
    let at = |a: i32, b: i32| hash((ix + a).rem_euclid(px), (iy + b).rem_euclid(py), seed);
    mix(mix(at(0, 0), at(1, 0), fx), mix(at(0, 1), at(1, 1), fx), fy)
}

/// How far inside the crate a point of a square is (negative outside), with its corners
/// rounded off.
fn inside(u: f32, v: f32, j: Joins, inset: f32, round: f32) -> f32 {
    let far = 9.0;
    let side = |bit: u8, d: f32| if j & bit != 0 { far } else { d - inset };
    let (l, r, t, b) = (side(LEFT, u), side(RIGHT, 1.0 - u), side(UP, v), side(DOWN, 1.0 - v));
    let (dx, dy) = (l.min(r), t.min(b));
    let mut d = if dx < round && dy < round { round - (round - dx).hypot(round - dy) } else { dx.min(dy) };
    for (bit, a, b) in CORNERS {
        if j & a != 0 && j & b != 0 && j & bit == 0 {
            let x = if a == LEFT { u } else { 1.0 - u };
            let y = if b == UP { v } else { 1.0 - v };
            d = d.min(x.max(0.0).hypot(y.max(0.0)) - inset);
        }
    }
    d
}

type Rgb = [f32; 3];

fn blend(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}

fn hex(c: u32) -> Rgb {
    let c = rgb(c);
    [c.r, c.g, c.b]
}

/// One point of a surface: its height, its colour and how much it shines.
struct Point {
    h: f32,
    color: Rgb,
    shine: f32,
}

/// A stuffed sack: woven, plump at the edges, stitched, with a tea leaf printed on it.
fn tea(u: f32, v: f32, d: f32) -> Point {
    let n = 11.0;
    let (a, b) = (u * n * PI * 2.0, v * n * PI * 2.0);
    let over = (a / 2.0).sin() * (b / 2.0).sin();
    let weave = if over > 0.0 { a.cos().abs() } else { b.cos().abs() };
    let plump = 0.12 * (1.0 - (1.0 - (d / 0.24).clamp(0.0, 1.0)).powi(2));
    let sag = noise(u * 3.0, v * 3.0, 3, 3, 5) * 0.035;
    let blotch = noise(u * 5.0, v * 5.0, 5, 5, 9);
    let mut color = blend(hex(0xe9bd58), hex(0xfbe08f), 0.65 * blotch + 0.35 * weave);
    // Stitches along the edge.
    let along = if (d - 0.115).abs() < 0.016 { ((u + v) * 9.0).fract() } else { 1.0 };
    let stitch = along < 0.55;
    if stitch {
        color = hex(0x9a6a1c);
    }
    // The leaf.
    let (x, y) = (u - 0.5, v - 0.5);
    let (s, c) = (-0.75f32).sin_cos();
    let (lx, ly) = (x * c + y * s, y * c - x * s);
    let half = 0.125 * (1.0 - (lx / 0.27).powi(2)).max(0.0);
    let print = 0.75 + 0.25 * weave;
    if lx.abs() < 0.27 && ly.abs() < half {
        let vein = ly.abs() < 0.013 || ((lx + ly.abs() * 0.9) * 13.0).rem_euclid(1.0) < 0.17;
        color = blend(color, if vein { hex(0xf0d07a) } else { hex(0x7c8a2c) }, print);
    } else if ly.abs() < 0.013 && (0.26..0.36).contains(&lx) {
        color = blend(color, hex(0x7c8a2c), print);
    }
    Point { h: plump + sag + 0.006 * weave + if stitch { 0.012 } else { 0.0 }, color, shine: 0.03 }
}

/// Three planks with grain and knots, in a frame.
fn timber(u: f32, v: f32, d: f32) -> Point {
    let k = (v * 3.0).floor().min(2.0);
    let f = v * 3.0 - k;
    let seed = 20 + k as u32;
    let gap = f.min(1.0 - f) / 3.0;
    let mut bend = noise(u * 3.0, v * 9.0, 3, 9, seed) * 0.9;
    let mut knot: f32 = 9.0;
    for (x, y, row) in [(0.30, 0.52, 1.0), (0.72, 0.18, 0.0), (0.60, 0.83, 2.0)] {
        if row == k {
            let r = ((u - x) * 0.75).hypot((v - y) * 1.25);
            knot = knot.min(r);
            bend += 1.7 * (-(r / 0.075).powi(2)).exp();
        }
    }
    let rings = ((f * 3.2 + bend * 1.5) * PI * 2.0).sin() * 0.5 + 0.5;
    let fine = noise(u * 6.0, v * 80.0, 6, 80, seed + 40);
    let tone = hash(k as i32, 3, 77);
    let base = blend(hex(0xcf6c33), hex(0xe58a4e), tone);
    let mut color = blend(base, hex(0xa9501f), 0.42 * rings.powf(1.5) + 0.32 * fine);
    if knot < 0.045 {
        color = blend(hex(0x6b2f10), hex(0x9a4a1d), knot / 0.045);
    }
    let groove = smooth(0.0, 0.02, gap);
    color = blend(hex(0x5e2a0f), color, 0.25 + 0.75 * groove);
    // A frame of lighter wood goes round every crate, so that two side by side stay two.
    let frame = 1.0 - smooth(0.115, 0.13, d);
    if frame > 0.0 {
        let grain = noise(u * 5.0, v * 5.0, 5, 5, 71) * 0.6 + fine * 0.4;
        color = blend(color, blend(hex(0xf0a263), hex(0xd07a3c), grain), frame);
    }
    let seam = 1.0 - smooth(0.0, 0.016, (d - 0.128).abs());
    color = blend(color, hex(0x55240c), 0.75 * seam);
    let bevel = 0.07 * smooth(0.0, 0.05, d) + 0.022 * frame;
    let groove = groove.max(frame);
    Point { h: bevel + 0.028 * groove - 0.008 * rings - 0.006 * fine, color, shine: 0.10 }
}

/// A riveted plate of worn iron, with a raised cross.
fn iron(u: f32, v: f32, d: f32) -> Point {
    let brushed = noise(u * 4.0, v * 90.0, 4, 90, 61) * 0.6 + noise(u * 9.0, v * 9.0, 9, 9, 62) * 0.4;
    let mut color = blend(hex(0x7f95aa), hex(0xa9bccb), brushed);
    let mut h = 0.075 * smooth(0.0, 0.05, d) - 0.03 * smooth(0.085, 0.105, d) - 0.004 * brushed;
    for (x, y) in [(0.21, 0.21), (0.79, 0.21), (0.21, 0.79), (0.79, 0.79)] {
        let r = (u - x).hypot(v - y);
        if r < 0.085 {
            h += 0.05 * (1.0 - (r / 0.085).powi(2)).max(0.0).sqrt();
            color = blend(color, hex(0xb7c7d4), 0.6);
        } else {
            color = blend(color, hex(0x4a6076), 0.6 * (1.0 - smooth(0.085, 0.125, r)));
        }
    }
    // The bolt in the middle: six-sided.
    let (x, y) = (u - 0.5, v - 0.5);
    let hexagon = x.abs().max((x * 0.5 + y * 0.866).abs()).max((x * 0.5 - y * 0.866).abs());
    if hexagon < 0.125 {
        h += 0.045 * smooth(0.125, 0.095, hexagon);
        color = blend(hex(0x5d758b), hex(0x8197aa), smooth(0.125, 0.05, hexagon));
        if x.hypot(y) < 0.055 {
            h -= 0.02;
            color = hex(0x465c71);
        }
    }
    let scratch = noise(u * 7.0 + v * 5.0, v * 40.0 - u * 6.0, 1000, 1000, 63);
    if scratch > 0.86 {
        color = blend(color, hex(0xd4dfe7), 0.35);
    }
    Point { h, color, shine: 0.55 }
}

fn surface(good: Good, u: f32, v: f32, j: Joins) -> (Point, f32) {
    // Joined squares meet exactly, and the border of a tile carries on past them.
    let (wu, wv) = (u.rem_euclid(1.0), v.rem_euclid(1.0));
    match good {
        Good::Tea => {
            let d = inside(u, v, j, 0.03, 0.2);
            (tea(wu, wv, d), d)
        }
        Good::Timber => {
            let d = inside(u, v, j, 0.03, 0.05);
            (timber(wu, wv, d), d)
        }
        Good::Iron => {
            let d = inside(u, v, j, 0.03, 0.09);
            (iron(wu, wv, d), d)
        }
    }
}

/// Light from above and to the left.
fn lit(point: &Point, dx: f32, dy: f32) -> Rgb {
    let len = (dx * dx + dy * dy + 1.0).sqrt();
    let (nx, ny, nz) = (-dx / len, -dy / len, 1.0 / len);
    let (lx, ly, lz) = (-0.42, -0.68, 0.60);
    let facing = nx * lx + ny * ly + nz * lz;
    let light = 0.50 + 0.86 * facing.max(0.0) + 0.10 * (-ny).max(0.0);
    // Halfway between the light and the eye.
    let half = (nx * -0.235 + ny * -0.38 + nz * 0.894).max(0.0);
    let shine = point.shine * half.powi(24) * 0.55;
    point.color.map(|c| (c * light + shine).clamp(0.0, 1.0))
}

fn bake_crates() -> (Image, Vec<u8>, usize) {
    let kinds: Vec<u8> = (0..=255).filter(|&j| tidy(j) == j).collect();
    let mut places = vec![0; 256];
    for (i, &j) in kinds.iter().enumerate() {
        places[j as usize] = i as u8;
    }
    let count = kinds.len() * Good::ALL.len();
    let (w, h) = (ACROSS * CELL, count.div_ceil(ACROSS) * CELL);
    let mut bytes = vec![0u8; w * h * 4];
    // Four threads' worth of rows of tiles at a time.
    let strips = bytes.chunks_mut(w * CELL * 4);
    std::thread::scope(|scope| {
        for (row, strip) in strips.enumerate() {
            let kinds = &kinds;
            scope.spawn(move || {
                for col in 0..ACROSS {
                    let i = row * ACROSS + col;
                    if i >= count {
                        break;
                    }
                    let (good, j) = (Good::ALL[i / kinds.len()], kinds[i % kinds.len()]);
                    for y in 0..CELL {
                        for x in 0..CELL {
                            let at = |x: usize| (x as f32 + 0.5 - EDGE as f32) / TILE as f32;
                            let (u, v) = (at(x), at(y));
                            let (p, d) = surface(good, u, v, j);
                            let e = 0.6 / TILE as f32;
                            let slope = |a: f32, b: f32| {
                                (surface(good, u + a, v + b, j).0.h - surface(good, u - a, v - b, j).0.h) / (2.0 * e)
                            };
                            let mut c = lit(&p, slope(e, 0.0), slope(0.0, e));
                            // Darker right at the edge.
                            let rim = smooth(0.0, 0.045, d);
                            c = c.map(|v| v * (0.45 + 0.55 * rim));
                            let alpha = (d * TILE as f32 + 0.5).clamp(0.0, 1.0);
                            let to = (y * w + col * CELL + x) * 4;
                            for (k, v) in c.into_iter().chain([alpha]).enumerate() {
                                strip[to + k] = (v * 255.0) as u8;
                            }
                        }
                    }
                }
            });
        }
    });
    (Image { bytes, width: w as u16, height: h as u16 }, places, kinds.len())
}

fn bake(w: usize, h: usize, f: impl Fn(f32, f32) -> [f32; 4]) -> Image {
    let mut bytes = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let c = f((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
            bytes.extend(c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
        }
    }
    Image { bytes, width: w as u16, height: h as u16 }
}

/// Four long planks, one above the other, in light grey-brown.
fn plank(u: f32, v: f32) -> [f32; 4] {
    let k = (v * 4.0).floor().min(3.0);
    let f = v * 4.0 - k;
    let seed = 90 + k as u32;
    let bend = noise(u * 4.0, v * 12.0, 4, 12, seed);
    let rings = ((f * 3.0 + bend * 2.0) * PI * 2.0).sin() * 0.5 + 0.5;
    let fine = noise(u * 10.0, v * 128.0, 10, 128, seed + 7);
    let mut c = 0.90 - 0.16 * rings * bend - 0.18 * fine + 0.10 * (hash(k as i32, 1, 5) - 0.5);
    // Lit along the top, dark in the gap; ends of planks here and there.
    let end = (u - hash(k as i32, 8, 5)).abs();
    let gap = (f / 4.0).min((1.0 - f) / 4.0).min(end * 2.0);
    c *= 0.45 + 0.55 * smooth(0.0, 0.018, gap);
    c += 0.10 * (smooth(0.02, 0.03, f / 4.0) - smooth(0.03, 0.05, f / 4.0));
    for x in [0.03, -0.03] {
        let nail = (u - hash(k as i32, 8, 5) - x).hypot((f - 0.5) / 8.0);
        c *= 0.6 + 0.4 * smooth(0.006, 0.012, nail);
    }
    [c, c * 0.985, c * 0.96, 1.0]
}

/// Painted plates with seams, rivets and a little wear.
fn plates(u: f32, v: f32) -> [f32; 4] {
    let row = (v * 4.0).floor();
    let (x, y) = ((u * 2.0 + 0.5 * (row % 2.0)).fract(), (v * 4.0).fract());
    let seam = (x.min(1.0 - x) / 2.0).min(y.min(1.0 - y) / 4.0);
    let grime = noise(u * 6.0, v * 6.0, 6, 6, 31) * 0.6 + noise(u * 24.0, v * 14.0, 24, 14, 32) * 0.4;
    let streak = noise(u * 40.0, v * 3.0, 40, 3, 33);
    let mut c = 0.97 - 0.10 * grime - 0.07 * streak * streak;
    c *= 0.80 + 0.20 * smooth(0.0, 0.008, seam);
    let rivet = |a: f32, n: f32| ((a * n).fract() - 0.5) / n;
    let near = if y < 0.5 { y } else { 1.0 - y } / 4.0 - 0.024;
    let r = (rivet(u, 24.0)).hypot(near);
    if r < 0.0075 {
        c += 0.07 * (1.0 - r / 0.0075);
    }
    [c, c, c, 1.0]
}

/// Textures that shrink well.
fn upload(image: &Image, repeat: bool) -> Texture2D {
    let t = Texture2D::from_image(image);
    // SAFETY: only used here, for this one texture, while nothing is being drawn.
    let ctx = unsafe { get_internal_gl() }.quad_context;
    let id = t.raw_miniquad_id();
    if repeat {
        ctx.texture_set_wrap(id, TextureWrap::Repeat, TextureWrap::Repeat);
    }
    ctx.texture_generate_mipmaps(id);
    ctx.texture_set_filter(id, FilterMode::Linear, MipmapFilterMode::Linear);
    t
}

/// The vertex half of every shader here.
pub const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying highp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}";

impl Art {
    fn new() -> Art {
        let (crates, places, kinds) = bake_crates();
        let light = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: "#version 100
varying highp vec2 uv;
varying lowp vec4 color;
uniform sampler2D Texture;
void main() { gl_FragColor = color * texture2D(Texture, uv); }",
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        Art {
            crates: upload(&crates, false),
            places,
            kinds,
            planks: upload(&bake(512, 256, plank), true),
            paint: upload(&bake(512, 512, plates), true),
            glow: upload(
                &bake(128, 128, |u, v| {
                    let r = (1.0 - 2.0 * (u - 0.5).hypot(v - 0.5)).max(0.0);
                    [1.0, 1.0, 1.0, r * r * (3.0 - 2.0 * r) * (0.4 + 0.6 * r)]
                }),
                false,
            ),
            shadow: upload(
                &bake(64, 64, |u, v| {
                    let side = |x: f32| smooth(0.0, 0.5, x) * smooth(0.0, 0.5, 1.0 - x);
                    [1.0, 1.0, 1.0, side(u) * side(v)]
                }),
                false,
            ),
            light: light.ok(),
        }
    }

    /// One square of a crate, its top left corner at (x, y).
    #[allow(clippy::too_many_arguments)]
    pub fn square(&self, pen: &Pen, x: f32, y: f32, good: Good, j: Joins, size: f32, tint: Color) {
        let i = good.index() * self.kinds + self.places[tidy(j) as usize] as usize;
        let (w, h) = (self.crates.width(), self.crates.height());
        let part = |n: usize, whole: f32| ((n * CELL + EDGE) as f32 / whole, TILE as f32 / whole);
        let ((u, uw), (v, vh)) = (part(i % ACROSS, w), part(i / ACROSS, h));
        let p = pen.inner(x + 0.5, y + 0.5, size, 0.0);
        // A hair larger, so that no line shows between squares that join.
        let o = 0.5 + 0.004;
        let q = [(-o, -o), (o, -o), (o, o), (-o, o)];
        p.textured(q, [(u, v), (u + uw, v), (u + uw, v + vh), (u, v + vh)], &self.crates, [tint; 4]);
    }

    /// The soft shadow behind one square.
    pub fn cast(&self, pen: &Pen, x: f32, y: f32, size: f32, dark: f32) {
        let r = 0.86 * size;
        let (x, y) = (x + 0.5, y + 0.5);
        let q = [(x - r, y - r), (x + r, y - r), (x + r, y + r), (x - r, y + r)];
        let c = Color::new(0.0, 0.03, 0.06, dark);
        pen.textured(q, [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], &self.shadow, [c; 4]);
    }

    /// Light around a point on the screen, added to what's there.
    pub fn shine(&self, at: Vec2, r: f32, color: Color) {
        self.shine_flat(at, r, r, color);
    }

    /// The same, wider than it is high.
    pub fn shine_flat(&self, at: Vec2, rx: f32, ry: f32, color: Color) {
        if let Some(m) = &self.light {
            gl_use_material(m);
        }
        let to = DrawTextureParams { dest_size: Some(vec2(2.0 * rx, 2.0 * ry)), ..Default::default() };
        draw_texture_ex(&self.glow, at.x - rx, at.y - ry, color, to);
        gl_use_default_material();
    }

    /// The same soft spot, in ordinary paint: puffs, foam, shadows on the water.
    pub fn puff(&self, at: Vec2, rx: f32, ry: f32, color: Color) {
        let to = DrawTextureParams { dest_size: Some(vec2(2.0 * rx, 2.0 * ry)), ..Default::default() };
        draw_texture_ex(&self.glow, at.x - rx, at.y - ry, color, to);
    }
}

impl Pen {
    /// Four corners in order, with a place in a texture and a colour for each.
    pub fn textured(&self, p: [(f32, f32); 4], uv: [(f32, f32); 4], texture: &Texture2D, c: [Color; 4]) {
        self.mesh(p, uv, Some(texture.weak_clone()), c);
    }

    /// Four corners in order, each with its own colour.
    pub fn shaded(&self, p: [(f32, f32); 4], c: [Color; 4]) {
        self.mesh(p, [(0.0, 0.0); 4], None, c);
    }

    /// Four corners with their own colours, for the material that adds light.
    pub fn lit_quad(&self, p: [(f32, f32); 4], c: [Color; 4]) {
        self.mesh(p, [(0.5, 0.5); 4], Some(art().glow.weak_clone()), c);
    }

    fn mesh(&self, p: [(f32, f32); 4], uv: [(f32, f32); 4], texture: Option<Texture2D>, c: [Color; 4]) {
        let vertices = (0..4)
            .map(|i| {
                let at = self.point(p[i].0, p[i].1);
                Vertex::new(at.x, at.y, 0.0, uv[i].0, uv[i].1, c[i])
            })
            .collect();
        draw_mesh(&Mesh { vertices, indices: vec![0, 1, 2, 0, 2, 3], texture });
    }

    /// Planks across a rectangle, one plank `wide`, darker or lighter from one end to the other.
    pub fn planks(&self, a: Area, wide: f32, upright: bool, from: Color, to: Color) {
        let at = |x: f32, y: f32| {
            let (along, over) = if upright { (y, x) } else { (x, y) };
            (along / (wide * 8.0) + a.x * 0.13, over / (wide * 4.0))
        };
        let q = [(a.x, a.y), (a.x + a.w, a.y), (a.x + a.w, a.y + a.h), (a.x, a.y + a.h)];
        let c = if upright { [from, to, to, from] } else { [from, from, to, to] };
        self.textured(q, q.map(|(x, y)| at(x - a.x, y - a.y)), &art().planks, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_47_ways_to_join() {
        assert_eq!((0..=255u8).filter(|&j| tidy(j) == j).count(), 47);
    }

    #[test]
    fn joined_squares_reach_the_edge_and_others_do_not() {
        assert!(inside(0.0, 0.5, LEFT, 0.03, 0.1) > 0.0);
        assert!(inside(0.0, 0.5, 0, 0.03, 0.1) < 0.0);
        // The inner corner of an L is cut out.
        assert!(inside(0.01, 0.01, LEFT | UP, 0.03, 0.1) < 0.0);
        assert!(inside(0.01, 0.01, LEFT | UP | 16, 0.03, 0.1) > 0.0);
    }

    #[test]
    fn surfaces_repeat_from_square_to_square() {
        for x in [0.0, 0.3, 0.77] {
            assert!((noise(x * 5.0, 0.0, 5, 5, 1) - noise(x * 5.0, 5.0, 5, 5, 1)).abs() < 1e-4);
        }
    }
}
