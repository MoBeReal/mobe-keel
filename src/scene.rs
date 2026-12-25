//! What's around the ship: the sky and its light through the day, the coast, and the
//! sea. The sky and the water are worked out on the graphics card; if it can't, plain
//! colours take their place.

use crate::art::{art, VERTEX};
use crate::play::PORTS;
use crate::ui::*;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};
use macroquad::prelude::*;
use std::cell::{OnceCell, RefCell};
use std::f32::consts::PI;

// ----- The time of day ---------------------------------------------------------------

/// The light at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    top: Color,
    pub mid: Color,
    pub low: Color,
    /// The sun: its colour, and its place across the window and down to the horizon.
    sun: Color,
    sun_at: Vec2,
    moon: f32,
    stars: f32,
    /// Clouds: how much of the sky, and their bright and dark sides.
    cloud: f32,
    cloud_lit: Color,
    cloud_dark: Color,
    /// The water far away and close by.
    pub far: Color,
    near: Color,
    deep: Color,
    /// The coast.
    pub land: Color,
    /// Multiplies the colours of the ship.
    pub ship: Color,
    /// How bright the lamps are.
    pub lamps: f32,
}

const fn sky(top: u32, mid: u32, low: u32) -> [Color; 3] {
    [rgb(top), rgb(mid), rgb(low)]
}

/// One sky for each port, round and round: morning, noon, afternoon, sunset, dusk,
/// night, the glow over the city and dawn.
fn moments() -> [Light; PORTS] {
    let make =
        |[top, mid, low]: [Color; 3], sun: u32, at: (f32, f32), cloud: [u32; 2], sea: [u32; 3], land: u32| Light {
            top,
            mid,
            low,
            sun: rgb(sun),
            sun_at: vec2(at.0, at.1),
            moon: 0.0,
            stars: 0.0,
            cloud: 0.5,
            cloud_lit: rgb(cloud[0]),
            cloud_dark: rgb(cloud[1]),
            far: rgb(sea[0]),
            near: rgb(sea[1]),
            deep: rgb(sea[2]),
            land: rgb(land),
            ship: WHITE,
            lamps: 0.0,
        };
    let morning = make(
        sky(0x4fb0dd, 0x9adbee, 0xeaf7ea),
        0xfff0b8,
        (0.755, 0.40),
        [0xffffff, 0xb4d3e2],
        [0x46aebe, 0x0f6a82, 0x06384a],
        0x6fae8f,
    );
    let noon = make(
        sky(0x2492d6, 0x68c1ea, 0xd3f0f4),
        0xfffbe6,
        (0.745, 0.25),
        [0xffffff, 0xa3cbe2],
        [0x2fa3c4, 0x0a6488, 0x04334d],
        0x5fa77f,
    );
    let afternoon = make(
        sky(0x4b9fcb, 0xb7d6cf, 0xffe3a6),
        0xffe08a,
        (0.755, 0.58),
        [0xfff4da, 0xc7b9a8],
        [0x5faeb0, 0x14657a, 0x073545],
        0x8aa36c,
    );
    let sunset = Light {
        ship: rgb(0xffe6d2),
        lamps: 0.45,
        ..make(
            sky(0x40508f, 0xe07f79, 0xffc36b),
            0xffb050,
            (0.76, 0.86),
            [0xffb98a, 0x80577f],
            [0xc98472, 0x2b4a6e, 0x10243f],
            0x5f5a72,
        )
    };
    let dusk = Light {
        stars: 0.35,
        ship: rgb(0xc9c4e2),
        lamps: 0.85,
        ..make(
            sky(0x1b2456, 0x62508f, 0xf0958a),
            0xff8a5c,
            (0.76, 1.12),
            [0xc98aa0, 0x3f3a68],
            [0x7a6796, 0x1d3157, 0x0b1830],
            0x35385c,
        )
    };
    let night = Light {
        stars: 1.0,
        moon: 1.0,
        cloud: 0.38,
        ship: rgb(0xa3b0d6),
        lamps: 1.0,
        ..make(
            sky(0x070d26, 0x14264f, 0x35557f),
            0x000000,
            (0.76, 1.4),
            [0x5d76a0, 0x1a2748],
            [0x2a4870, 0x10294a, 0x060f22],
            0x16243f,
        )
    };
    let dawn = Light {
        stars: 0.15,
        ship: rgb(0xf1dfe6),
        lamps: 0.4,
        ..make(
            sky(0x4a67ab, 0xd9a0b4, 0xffdcae),
            0xffcf94,
            (0.755, 0.84),
            [0xffd6c6, 0x9a86ab],
            [0xb59aa9, 0x2c5a7c, 0x0e2a45],
            0x6b7488,
        )
    };
    let city = Light {
        stars: 0.45,
        cloud: 0.42,
        ship: rgb(0xb4a9d8),
        lamps: 1.0,
        ..make(
            sky(0x0a0a2a, 0x36265f, 0xb4607c),
            0x000000,
            (0.76, 1.4),
            [0x8a5a86, 0x231c46],
            [0x6e4a78, 0x1b2350, 0x0a0f28],
            0x1e1d3e,
        )
    };
    let mist = Light {
        cloud: 0.62,
        ship: rgb(0xf6f3dc),
        lamps: 0.15,
        ..make(
            sky(0x5fa3a8, 0xb4d6bd, 0xfff0c0),
            0xffe9a0,
            (0.755, 0.62),
            [0xfffbe4, 0xa9c4bb],
            [0x86bcae, 0x1c6b70, 0x083a42],
            0x7da588,
        )
    };
    [morning, noon, afternoon, sunset, dusk, night, city, dawn, mist]
}

fn storm_light() -> Light {
    Light {
        top: rgb(0x10182e),
        mid: rgb(0x2b3c58),
        low: rgb(0x6d8597),
        sun: rgb(0x8fa6b4),
        sun_at: vec2(0.80, 0.62),
        moon: 0.0,
        stars: 0.0,
        cloud: 1.0,
        cloud_lit: rgb(0x5a6d86),
        cloud_dark: rgb(0x172138),
        far: rgb(0x43677a),
        near: rgb(0x17405a),
        deep: rgb(0x081c2c),
        land: rgb(0x2a3d50),
        ship: rgb(0xd3dcea),
        lamps: 0.9,
    }
}

/// The storm with a little of the time of day behind it: a green noon, a red evening.
fn stormy(clear: &Light) -> Light {
    let s = storm_light();
    let some = |a: Color, b: Color, dim: f32, k: f32| mix_color(a, darker(b, dim), k);
    Light {
        top: some(s.top, clear.top, 0.42, 0.45),
        mid: some(s.mid, clear.mid, 0.52, 0.65),
        low: some(s.low, clear.low, 0.80, 0.78),
        sun: some(s.sun, clear.sun, 0.75, 0.40),
        cloud_lit: some(s.cloud_lit, clear.cloud_lit, 0.55, 0.40),
        cloud_dark: some(s.cloud_dark, clear.cloud_dark, 0.30, 0.45),
        far: some(s.far, clear.far, 0.70, 0.65),
        near: some(s.near, clear.near, 0.75, 0.45),
        deep: some(s.deep, clear.deep, 0.75, 0.45),
        land: some(s.land, clear.land, 0.55, 0.40),
        ship: some(s.ship, clear.ship, 0.95, 0.50),
        ..s
    }
}

impl Light {
    /// `day` counts ports: 0 is morning, and PORTS is the next morning.
    pub fn at(day: f32, storm: bool) -> Light {
        if storm {
            return stormy(&Light::at(day, false));
        }
        let all = moments();
        let day = day.max(0.0);
        let (i, t) = (day.floor() as usize, day.fract());
        let (a, b) = (all[i % PORTS], all[(i + 1) % PORTS]);
        let c = |f: fn(&Light) -> Color| mix_color(f(&a), f(&b), t);
        let n = |f: fn(&Light) -> f32| mix(f(&a), f(&b), t);
        Light {
            top: c(|l| l.top),
            mid: c(|l| l.mid),
            low: c(|l| l.low),
            sun: c(|l| l.sun),
            sun_at: a.sun_at.lerp(b.sun_at, t),
            moon: n(|l| l.moon),
            stars: n(|l| l.stars),
            cloud: n(|l| l.cloud),
            cloud_lit: c(|l| l.cloud_lit),
            cloud_dark: c(|l| l.cloud_dark),
            far: c(|l| l.far),
            near: c(|l| l.near),
            deep: c(|l| l.deep),
            land: c(|l| l.land),
            ship: c(|l| l.ship),
            lamps: n(|l| l.lamps),
        }
    }
}

// ----- Shaders -------------------------------------------------------------------------

const NOISE: &str = "
float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
";

const HEAD: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
varying lowp vec4 color;
";

/// uv: (0, 0) at the top left, (1, 1) at the right on the horizon.
const SKY: &str = "
uniform vec4 top; uniform vec4 mid; uniform vec4 low; uniform vec4 sun;
uniform vec4 glow; uniform vec4 dark;
uniform vec4 place;   // the sun's x and y, the width over the height, the time
uniform vec4 amounts; // moon, stars, cloud, flash
uniform vec4 more;    // northern lights
float fbm(vec2 p) {
    float s = 0.0, a = 0.5;
    for (int i = 0; i < 5; i++) {
        s += a * noise(p);
        p = mat2(1.6, 1.2, -1.2, 1.6) * p + 7.3;
        a *= 0.5;
    }
    return s;
}
void main() {
    float y = uv.y;
    vec2 p = vec2(uv.x * place.z, y);
    vec3 c = mix(top.rgb, mid.rgb, smoothstep(0.0, 0.62, y));
    c = mix(c, low.rgb, smoothstep(0.42, 1.0, y));
    // Stars, some of them twinkling.
    vec2 g = p * 46.0;
    vec2 cell = floor(g);
    float h = hash(cell);
    vec2 at = vec2(hash(cell + 3.1), hash(cell + 8.7)) * 0.7 + 0.15;
    float star = smoothstep(0.10, 0.0, length(fract(g) - at)) * step(0.80, h);
    star *= 0.55 + 0.45 * sin(place.w * (1.5 + 3.0 * h) + h * 50.0);
    c += star * amounts.y * smoothstep(1.0, 0.35, y) * vec3(0.95, 0.97, 1.0) * (h - 0.7) * 4.0;
    // Northern lights: two curtains that fold slowly.
    if (more.x > 0.01) {
        for (int i = 0; i < 2; i++) {
            float f = float(i);
            float bend = noise(vec2(uv.x * 3.2 + f * 5.0, place.w * 0.10 + f)) * 0.30
                       + noise(vec2(uv.x * 8.0 - f * 3.0, place.w * 0.16)) * 0.07;
            float foot = 0.34 + 0.20 * f + bend - 0.12;
            float up = foot - y;
            float pleat = 0.45 + 0.55 * noise(vec2(uv.x * 42.0 + bend * 30.0, place.w * 0.35 + f * 9.0));
            float veil = smoothstep(-0.015, 0.03, up) * exp(-max(up, 0.0) * 5.5) * pleat;
            vec3 hue = mix(vec3(0.18, 0.95, 0.55), vec3(0.50, 0.28, 0.90), smoothstep(0.03, 0.34, up));
            c += hue * veil * (0.62 - 0.22 * f) * more.x * (0.45 + 0.55 * noise(vec2(uv.x * 2.0 + f, place.w * 0.12)));
        }
    }
    // The sun and the light round it.
    float d = length((uv - place.xy) * vec2(place.z, 1.0));
    float up = 1.0 - amounts.z * step(0.95, amounts.z);
    c += sun.rgb * (0.34 * exp(-d * 4.2) + 0.30 * exp(-d * d * 70.0) * up) * (1.0 - c * 0.55);
    c = mix(c, min(sun.rgb * 1.05 + vec3(0.10, 0.20, 0.22), 1.0), smoothstep(0.066, 0.061, d) * up * step(0.01, sun.r));
    // The moon.
    vec2 m = (uv - vec2(0.755, 0.30)) * vec2(place.z, 1.0);
    float r = length(m);
    float face = smoothstep(0.058, 0.053, r);
    float seas = 0.80 + 0.20 * smoothstep(0.35, 0.65, noise(m * 38.0 + 4.0));
    c += vec3(0.55, 0.65, 0.85) * 0.40 * exp(-r * 6.0) * amounts.x;
    c = mix(c, vec3(0.97, 0.96, 0.88) * seas, face * amounts.x);
    // Clouds, as on a ceiling that runs away to the horizon.
    float far = 1.0 / (1.18 - y * 0.92);
    vec2 q = vec2((uv.x - 0.5) * place.z * far * 1.7, far * 2.6) + vec2(place.w * 0.035, 0.0);
    float n = fbm(q);
    vec2 to = normalize(vec2((place.x - uv.x) * place.z, (place.y - uv.y) * 0.8) + 0.001);
    float n2 = fbm(q + to * vec2(0.16, -0.16));
    float edge = 0.62 - 0.30 * amounts.z;
    float body = smoothstep(edge, edge + 0.20, n) * smoothstep(1.0, 0.80, y);
    float bright = clamp(0.60 + (n - n2) * 3.4 - (n - edge) * 0.75, 0.0, 1.0);
    vec3 cloud = mix(dark.rgb, glow.rgb, bright);
    cloud += sun.rgb * exp(-d * 5.0) * 0.30 * bright * up;
    cloud += amounts.w * (0.05 + 0.75 * smoothstep(0.45, 0.8, n) * exp(-abs(uv.x - 0.3) * 1.5)) * vec3(0.50, 0.55, 0.72);
    c = mix(c, cloud, body * 0.93);
    c += amounts.w * 0.05;
    // Mist over the water.
    c = mix(c, low.rgb, 0.55 * smoothstep(0.84, 1.0, y) * (1.0 - 0.75 * smoothstep(0.066, 0.061, d) * up));
    // Fine grain hides bands of colour.
    c += (hash(uv * 913.0) - 0.5) / 160.0;
    gl_FragColor = vec4(c, 1.0);
}";

/// The open sea. uv: (0, 0) on the horizon at the left, (1, 1) at the bottom right.
const SEA: &str = "
uniform sampler2D Mirror;
uniform vec4 distant; uniform vec4 nearby; uniform vec4 sun;
uniform vec4 place;   // the sun's x, how high it is, the width over the height, the time
uniform vec4 amounts; // roughness, the moon, height of this over the sky's, how much sun
void main() {
    float y = uv.y;
    float z = 1.0 / (y + 0.055);
    float t = place.w;
    vec2 w = vec2((uv.x - 0.5) * place.z * z * 2.4, z * 3.0);
    vec2 stretch = vec2(1.0, 2.3);
    float a = noise(w * stretch + vec2(t * 0.8, t * 1.5));
    float b = noise(w * stretch * 2.3 + vec2(-t * 1.3, t * 1.9) + 9.0);
    float c = noise(w * stretch * 5.1 + vec2(t * 1.1, -t * 2.2) + 31.0);
    float close = smoothstep(0.0, 0.35, y);
    float wave = a * 0.55 + b * 0.30 + c * 0.15 * close;
    float slope = (wave - 0.5) * amounts.x;
    // What the water reflects, broken up by the waves.
    vec2 m = vec2(uv.x + slope * (0.012 + 0.05 * y), 1.0 - (y * 1.25 + abs(slope) * 0.10 + slope * 0.05) * amounts.z);
    vec3 mirror = texture2D(Mirror, clamp(m, 0.003, 0.997)).rgb;
    vec3 body = mix(distant.rgb, nearby.rgb, smoothstep(0.0, 0.75, y));
    body *= 0.86 + 0.34 * wave;
    float shine = mix(0.62, 0.20, smoothstep(0.0, 0.6, y));
    vec3 col = mix(body, mirror, shine);
    // Bright crests and dark troughs.
    col += (smoothstep(0.60, 0.80, wave) * 0.13 - smoothstep(0.42, 0.22, wave) * 0.09) * (0.35 + close) * (0.4 + distant.rgb);
    // The path of the sun, or the moon.
    float dx = (uv.x - place.x) * place.z;
    float path = exp(-dx * dx / (0.006 + 0.055 * y + 0.03 * y * y));
    float glint = smoothstep(0.52, 0.80, wave) + 0.25 * exp(-y * 9.0);
    col += (sun.rgb * amounts.w + vec3(0.60, 0.70, 0.90) * amounts.y) * path * glint * (1.0 - 0.45 * y);
    // White caps in rough water.
    float cap = smoothstep(0.70, 0.80, wave) * smoothstep(1.0, 2.2, amounts.x);
    col = mix(col, vec3(0.80, 0.88, 0.91), cap * 0.55);
    gl_FragColor = vec4(col, 1.0);
}";

/// A swell close by, seen from the side. uv is in squares of the hold: across from the
/// left of the window, and down from the middle of the waves.
const SWELL: &str = "
uniform vec4 nearby; uniform vec4 deep; uniform vec4 glow;
uniform vec4 shape; // height, length, speed, the time
uniform vec4 look;  // a pixel, how clear, foam, how deep it goes
void main() {
    float t = shape.w;
    float k = uv.x / shape.y;
    float line = (sin(k + t * shape.z) + 0.6 * sin(k * 0.43 - t * shape.z * 0.6)) * shape.x;
    line += (noise(vec2(uv.x * 1.3 + t * 0.7, t * 0.6)) - 0.5) * shape.x * 0.9;
    float d = uv.y - line;
    float inside = smoothstep(-look.x, look.x, d);
    float down = clamp(d / look.w, 0.0, 1.0);
    vec3 c = mix(nearby.rgb, deep.rgb, sqrt(down));
    // Light from above, wavering.
    float ray = noise(vec2(uv.x * 0.9 - d * 0.35 + t * 0.25, t * 0.35));
    c += glow.rgb * 0.13 * smoothstep(0.45, 0.95, ray) * exp(-d * 0.75);
    vec2 q = vec2(uv.x * 1.1, d * 2.6);
    float net = abs(noise(q + vec2(t * 0.5, t * 0.3)) - noise(q * 1.4 - vec2(t * 0.4, 0.0) + 5.0));
    c += glow.rgb * 0.16 * smoothstep(0.10, 0.0, net) * exp(-d * 1.6);
    // The lit skin of the wave, and foam along it.
    c = mix(c, glow.rgb, 0.55 * exp(-d * 9.0));
    float bubbles = noise(vec2(uv.x * 7.0 + t, d * 11.0 - t * 0.7));
    float patchy = noise(vec2(uv.x * 0.8 - t * 0.35, 3.0));
    float thick = look.z * (0.05 + 0.30 * smoothstep(0.35, 0.85, patchy));
    float foam = smoothstep(thick, thick * 0.35, d) * (0.35 + 0.65 * smoothstep(0.10, 0.75, bubbles + 0.35 * exp(-d * 30.0)));
    c = mix(c, vec3(0.93, 0.98, 1.0) * (0.35 + 0.65 * glow.rgb), foam * 0.85);
    float a = mix(look.y, 1.0, smoothstep(0.0, 0.75, down));
    a = max(a, foam);
    gl_FragColor = vec4(c, a * inside);
}";

struct Shaders {
    sky: Option<Material>,
    sea: Option<Material>,
    swell: Option<Material>,
    /// The sky and the coast, for the water to reflect.
    mirror: RefCell<Option<RenderTarget>>,
}

thread_local! {
    static SHADERS: OnceCell<&'static Shaders> = const { OnceCell::new() };
}

fn shaders() -> &'static Shaders {
    SHADERS.with(|s| *s.get_or_init(|| Box::leak(Box::new(Shaders::new()))))
}

impl Shaders {
    fn new() -> Shaders {
        let make = |name: &str, body: &str, uniforms: &[&str], textures: &[&str]| {
            let fragment = format!("{HEAD}{NOISE}{body}");
            let made = load_material(
                ShaderSource::Glsl { vertex: VERTEX, fragment: &fragment },
                MaterialParams {
                    pipeline_params: PipelineParams {
                        color_blend: Some(BlendState::new(
                            Equation::Add,
                            BlendFactor::Value(BlendValue::SourceAlpha),
                            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                        )),
                        ..Default::default()
                    },
                    uniforms: uniforms.iter().map(|n| UniformDesc::new(n, UniformType::Float4)).collect(),
                    textures: textures.iter().map(|t| t.to_string()).collect(),
                },
            );
            if let Err(e) = &made {
                eprintln!("The {name} is drawn plainly: {e:?}");
            }
            made.ok()
        };
        Shaders {
            sky: make("sky", SKY, &["top", "mid", "low", "sun", "glow", "dark", "place", "amounts", "more"], &[]),
            sea: make("sea", SEA, &["distant", "nearby", "sun", "place", "amounts"], &["Mirror"]),
            swell: make("swell", SWELL, &["nearby", "deep", "glow", "shape", "look"], &[]),
            mirror: RefCell::new(None),
        }
    }
}

fn four(c: Color) -> [f32; 4] {
    [c.r, c.g, c.b, c.a]
}

/// A rectangle with its own colours at the corners, and uv from (0, 0) to `uv`.
fn sheet(a: Area, uv: (f32, f32), from: (f32, f32), top: Color, bottom: Color) {
    let pen = Pen::new(Vec2::ZERO, 1.0, 0.0);
    let q = [(a.x, a.y), (a.x + a.w, a.y), (a.x + a.w, a.y + a.h), (a.x, a.y + a.h)];
    let (u0, v0, u1, v1) = (from.0, from.1, uv.0, uv.1);
    let white = &art().planks; // any texture will do: the shaders don't look at it
    if (u0, v0, u1, v1) == (0.0, 0.0, 0.0, 0.0) {
        pen.shaded(q, [top, top, bottom, bottom]);
    } else {
        pen.textured(q, [(u0, v0), (u1, v0), (u1, v1), (u0, v1)], white, [top, top, bottom, bottom]);
    }
}

// ----- The backdrop --------------------------------------------------------------------

/// How much work the graphics card gets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Quality {
    Full,
    /// The sky is worked out at half size, which is a quarter of the work.
    Half,
    /// Simple shapes only.
    Simple,
}

/// Where the backdrop goes, and the state of the world.
#[derive(Clone, Copy)]
pub struct Backdrop {
    /// The sky: from the header down to the horizon, right across the window.
    pub sky: Area,
    pub bottom: f32,
    /// One square of the hold.
    pub s: f32,
    pub t: f32,
    pub light: Light,
    pub storm: bool,
    /// Lightning, 0 to 1.
    pub flash: f32,
    /// Which port, how many ports along the voyage is, and how far the coast has moved.
    pub day: f32,
    pub place: usize,
    pub dx: f32,
    pub quality: Quality,
}

/// Lightning at a time in the storm: how bright, and which strike it is.
pub fn lightning(t: f32) -> (f32, u32) {
    const EVERY: f32 = 6.5;
    let n = (t / EVERY).floor();
    let start = (((n + 1.0) * 0.618_034).fract() * 0.7 + 0.1) * EVERY;
    let since = t - n * EVERY - start;
    // One soft flash that fades: no flicker.
    let bright = if since < 0.0 { 0.0 } else { (since / 0.05).min(1.0) * (-since * 3.2).exp() };
    (if bright < 0.01 { 0.0 } else { bright }, n as u32)
}

impl Backdrop {
    fn sky(&self) {
        let (a, l) = (self.sky, &self.light);
        let Some(m) = shaders().sky.as_ref().filter(|_| self.quality != Quality::Simple) else {
            return self.plain_sky();
        };
        for (name, c) in [
            ("top", l.top),
            ("mid", l.mid),
            ("low", l.low),
            ("sun", l.sun),
            ("glow", l.cloud_lit),
            ("dark", l.cloud_dark),
        ] {
            m.set_uniform(name, four(c));
        }
        m.set_uniform("place", [l.sun_at.x, l.sun_at.y, a.w / a.h, self.t]);
        m.set_uniform("amounts", [l.moon, l.stars, l.cloud, self.flash]);
        // Over the ice, at night.
        let north =
            (1.0 - (self.day.rem_euclid(PORTS as f32) - 5.0).abs()).max(0.0) * if self.storm { 0.0 } else { 1.0 };
        m.set_uniform("more", [north * north, 0.0, 0.0, 0.0]);
        gl_use_material(m);
        sheet(a, (1.0, 1.0), (0.0, 0.0), WHITE, WHITE);
        gl_use_default_material();
    }

    /// The sky from simple shapes.
    fn plain_sky(&self) {
        let (a, l, s) = (self.sky, &self.light, self.s);
        let half = a.h * 0.55;
        sheet(Area { h: half, ..a }, (0.0, 0.0), (0.0, 0.0), l.top, l.mid);
        sheet(Area { y: a.y + half, h: a.h - half, ..a }, (0.0, 0.0), (0.0, 0.0), l.mid, l.low);
        for i in 0..(60.0 * l.stars) as i32 {
            let k = |m: f32| (i as f32 * m + 0.4).fract();
            disc(a.w * k(0.618), a.y + a.h * 0.7 * k(0.754), s * 0.035, with_alpha(WHITE, 0.75 * l.stars));
        }
        let at = |x: f32, y: f32| vec2(a.x + a.w * x, a.y + a.h * y);
        if !self.storm {
            let p = at(l.sun_at.x, l.sun_at.y);
            art().shine(p, a.h * 0.42, with_alpha(l.sun, 0.55));
            if l.sun_at.y < 0.95 {
                disc(p.x, p.y, a.h * 0.062, mix_color(l.sun, rgb(0xfffad8), 0.7));
                art().shine(p, a.h * 0.13, with_alpha(l.sun, 0.6));
            }
        }
        if l.moon > 0.0 {
            let p = at(0.755, 0.30);
            art().shine(p, a.h * 0.28, with_alpha(rgb(0x9fb4e0), 0.45 * l.moon));
            disc(p.x, p.y, a.h * 0.055, with_alpha(rgb(0xf7f4e0), l.moon));
        }
        let wide = a.w + 12.0 * s;
        for i in 0..if self.storm { 16 } else { 6 } {
            let k = |m: f32| (i as f32 * m + 0.17).fract();
            let x = (k(0.618) * wide + self.t * (0.18 + 0.12 * k(0.3)) * s).rem_euclid(wide) - 6.0 * s;
            let p = vec2(x, a.y + a.h * (0.12 + 0.50 * k(0.754)));
            let dark = mix_color(l.cloud_dark, l.cloud_lit, 2.5 * self.flash.min(0.3));
            for (dx, dy, r) in [(-1.7, 0.25, 1.3), (0.0, -0.15, 1.8), (1.8, 0.2, 1.4), (0.4, 0.45, 2.2)] {
                art().puff(p + vec2(dx, dy + 0.25) * s, r * 1.7 * s, r * 0.75 * s, with_alpha(dark, 0.65));
            }
            for (dx, dy, r) in [(-1.6, 0.1, 1.1), (0.0, -0.3, 1.6), (1.7, 0.05, 1.2)] {
                art().puff(p + vec2(dx, dy) * s, r * 1.6 * s, r * 0.7 * s, with_alpha(l.cloud_lit, 0.75));
            }
        }
    }

    /// The open sea from simple shapes: streaks of light that widen towards us.
    fn plain_sea(&self, a: Area) {
        let (l, s) = (&self.light, self.s);
        sheet(a, (0.0, 0.0), (0.0, 0.0), l.far, l.near);
        let sun = mix(l.sun_at.x, 0.755, l.moon) * a.w;
        let shine = if self.storm { 0.0 } else { l.moon.max(1.0 - smoothstep(0.98, 1.2, l.sun_at.y)) };
        for i in 0..130 {
            let k = |m: f32| (i as f32 * m + 0.29).fract();
            let depth = k(0.754).powf(1.7);
            let y = a.y + a.h * (0.015 + 0.95 * depth);
            let long = s * (0.35 + 2.6 * depth) * (0.6 + 0.8 * k(0.41));
            let sway = (self.t * (0.7 + k(0.23)) + i as f32).sin();
            let near_sun = i % 3 == 0;
            let x = if near_sun { sun + (k(0.618) - 0.5) * s * (1.5 + 7.0 * depth) } else { a.w * k(0.618) }
                + sway * s * 0.4;
            let color = if near_sun {
                with_alpha(mix_color(l.sun, rgb(0xdfe8ff), l.moon), 0.50 * shine * (0.6 + 0.4 * sway))
            } else {
                with_alpha(mix_color(l.far, l.low, 0.5), 0.22 + 0.12 * sway)
            };
            art().puff(vec2(x, y), long, s * (0.05 + 0.16 * depth), color);
        }
    }

    /// The coast, lightning, birds and sails: everything in front of the sky.
    fn coast(&self) {
        if self.flash > 0.0 {
            self.bolt();
        }
        self.ports(self.day);
        self.sails();
    }

    /// What flies. It's left out of the water, where it would only look like litter.
    fn flyers(&self) {
        if !self.storm {
            self.birds();
            self.visitors();
        }
    }

    pub fn lighthouse(&self, pen: Pen) {
        let (s, l) = (pen.scale, &self.light);
        let half = |y: f32| 0.30 + 0.17 * (y + 3.0) / 3.0;
        let band = |from: f32, to: f32, c: Color| {
            // Round: lit from the right, where the sun is.
            let c = multiply(c, l.ship);
            let shades = [0.62, 0.80, 1.0, 0.92];
            for (i, w) in [-1.0f32, -0.45, 0.25, 0.8, 1.0].windows(2).enumerate() {
                let (a, b) = (shades[i], if i == 3 { 0.86 } else { shades[i + 1] });
                pen.shaded(
                    [
                        (half(from) * w[0], from),
                        (half(from) * w[1], from),
                        (half(to) * w[1], to),
                        (half(to) * w[0], to),
                    ],
                    [darker(c, a), darker(c, b), darker(c, b), darker(c, a)],
                );
            }
        };
        let red = rgb(0xe0452a);
        band(-3.0, 0.2, rgb(0xfbf6ee));
        band(-2.45, -1.75, red);
        band(-1.05, -0.35, red);
        let metal = multiply(rgb(0x3a4a56), l.ship);
        for y in [-2.1, -0.75] {
            pen.rect(-0.06, y - 0.12, 0.12, 0.2, metal);
        }
        pen.rect(-0.44, -3.08, 0.88, 0.10, metal);
        for x in [-0.42, -0.2, 0.0, 0.2, 0.39] {
            pen.rect(x, -3.28, 0.03, 0.22, metal);
        }
        pen.rect(-0.21, -3.55, 0.42, 0.48, mix_color(rgb(0xbfe0e6), rgb(0xffe9a0), 0.35 + 0.65 * l.lamps));
        pen.rect(-0.02, -3.55, 0.04, 0.48, metal);
        pen.triangle([(-0.32, -3.53), (0.32, -3.53), (0.0, -3.95)], multiply(red, l.ship));
        pen.disc(0.0, -3.97, 0.05, metal);
        if l.lamps <= 0.02 {
            return;
        }
        let lamp = pen.point(0.0, -3.3);
        art().shine(lamp, s * 1.6, with_alpha(rgb(0xffe2a0), 0.8 * l.lamps));
        // The beam goes round: towards us it is short and wide, sideways long.
        let turn = self.t * 0.9;
        for side in [0.0, PI] {
            let (across, towards) = ((turn + side).cos(), (turn + side).sin());
            let reach = across * s * 15.0;
            let wide = s * (0.55 + 0.9 * (1.0 - across.abs()));
            let bright = l.lamps * 0.34 * across.abs().powf(0.6) * (0.75 + 0.25 * towards);
            if let Some(m) = &art().light {
                gl_use_material(m);
            }
            let flat = Pen::new(lamp, 1.0, 0.0);
            let (from, to) = (with_alpha(rgb(0xffe9b8), bright), with_alpha(rgb(0xffe9b8), 0.0));
            // Brightest along the middle.
            for k in [-1.0, 1.0] {
                flat.lit_quad(
                    [(0.0, 0.0), (reach, 0.0), (reach, wide * k), (0.0, s * 0.10 * k)],
                    [from, with_alpha(from, bright * 0.12), to, to],
                );
            }
            gl_use_default_material();
        }
    }

    /// Two small boats on their way along the horizon.
    fn sails(&self) {
        let (w, base, s, l) = (self.sky.w, self.sky.y + self.sky.h, self.s, &self.light);
        for (from, speed, size, color) in [(0.30, 0.10, 0.42, 0xfdf6ea), (0.62, -0.07, 0.30, 0xffcf9a)] {
            let wide = w + 4.0 * s;
            let x = (from * w + self.t * speed * s).rem_euclid(wide) - 2.0 * s;
            let rock = (self.t * 1.3 + from * 9.0).sin() * if self.storm { 0.16 } else { 0.05 };
            let pen = Pen::new(vec2(x, base + 0.05 * s), s * size, rock);
            let pen = if speed < 0.0 { pen.flipped() } else { pen };
            let tint = |c: u32| mix_color(multiply(rgb(c), l.ship), l.low, 0.28);
            pen.triangle([(-0.05, -0.35), (-0.05, -2.5), (-1.05, -0.35)], darker(tint(color), 0.90));
            pen.triangle([(0.06, -0.35), (0.06, -2.2), (0.95, -0.35)], tint(color));
            pen.quad([(-1.15, -0.25), (1.2, -0.25), (0.8, 0.15), (-0.85, 0.15)], tint(0x7c4630));
            if l.lamps > 0.3 {
                art().shine(pen.point(0.0, -0.5), s * 0.5, with_alpha(rgb(0xffc46a), 0.7 * l.lamps));
            }
        }
    }

    /// Gulls: gliding, with a few beats of the wings now and then.
    fn birds(&self) {
        let (a, s, l) = (self.sky, self.s, &self.light);
        let color = with_alpha(
            mix_color(multiply(rgb(0x3c4c58), l.ship), l.mid, 0.25),
            0.9 * (1.0 - 0.8 * l.stars) * (1.0 - self.near_port(8.0)),
        );
        for i in 0..6 {
            let f = i as f32;
            let t = self.t;
            let wide = a.w + 6.0 * s;
            let x = (f * 0.83 * s + a.w * (0.12 + 0.55 * (i / 4) as f32) + t * (0.42 + 0.02 * f) * s).rem_euclid(wide)
                - 3.0 * s;
            let y = a.y + a.h * (0.44 + 0.10 * (f * 0.7).sin()) + (t * 0.6 + f).sin() * 0.25 * s;
            let beat = smoothstep(0.1, 0.8, (t * 0.5 + f * 1.7).sin());
            let lift = 0.10 + 0.26 * (t * 9.0 + f).sin() * beat;
            let pen = Pen::new(vec2(x, y), s * (0.30 + 0.04 * (f * 2.0).sin()), 0.0);
            // Each wing in one piece: up to the bend, then down to the tip.
            for side in [-1.0, 1.0] {
                let bend = |dy: f32| (0.56 * side, -lift + dy);
                pen.quad([(0.0, -0.08), bend(-0.06), bend(0.08), (0.0, 0.10)], color);
                pen.triangle([bend(-0.06), bend(0.08), (1.25 * side, 0.06 - lift * 0.35)], color);
            }
            pen.ellipse(0.04, 0.02, 0.26, 0.10, 0.0, color);
        }
    }

    /// How close the voyage is to a port: 1 there, 0 well away from it.
    pub fn near_port(&self, port: f32) -> f32 {
        let d = (self.day.rem_euclid(PORTS as f32) - port).abs();
        (1.0 - 2.5 * d.min(PORTS as f32 - d)).clamp(0.0, 1.0)
    }

    /// Now and then, in the sky: balloons and shooting stars.
    fn visitors(&self) {
        let (a, s, l, t) = (self.sky, self.s, &self.light, self.t);
        // Balloons, over the windmills and at home.
        let up = self.near_port(2.0).max(self.near_port(0.0));
        if up > 0.0 {
            for (i, colors) in [[0xe8483a, 0xfff3e6], [0x2f8fb8, 0xffd84d]].into_iter().enumerate() {
                let f = i as f32;
                let wide = a.w + 6.0 * s;
                let x = (a.w * (0.16 + 0.60 * f) + 2.0 * s + t * (0.10 + 0.03 * f) * s).rem_euclid(wide) - 3.0 * s;
                let y = a.y + a.h * (0.40 + 0.08 * f) + (t * 0.35 + 2.0 * f).sin() * 0.3 * s + (1.0 - up) * -a.h * 0.7;
                self.balloon(Pen::new(vec2(x, y), s * (0.62 - 0.12 * f), (t * 0.5 + f).sin() * 0.04), colors);
            }
        }
        // Parrots in pairs, over the falls.
        let bright = self.near_port(8.0);
        if bright > 0.0 {
            for i in 0..6 {
                let (pair, second) = ((i / 2) as f32, (i % 2) as f32);
                let wide = a.w + 8.0 * s;
                let x =
                    (a.w * (0.10 + 0.36 * pair) - 1.35 * s * second + t * (1.05 + 0.10 * pair) * s).rem_euclid(wide);
                let y = a.h * (0.52 - 0.10 * (pair * 2.0).sin()) + 0.45 * s * second;
                let sway = (t * 0.9 + 2.0 * pair + 0.6 * second).sin() * 0.22 * s;
                let pen = Pen::new(vec2(x - 4.0 * s, a.y + y + sway), s * 0.46, -0.06);
                let coat = if i % 3 == 0 { [0x2a7fd0, 0xffc93c, 0x1f5fa8] } else { [0xe23c30, 0xffc93c, 0x2a7fd0] };
                self.parrot(pen, coat, t * 8.5 + i as f32 * 1.7, bright);
            }
        }
        if l.stars > 0.3 {
            // One shooting star at a time.
            let beat = t / 5.0;
            let (n, k) = (beat.floor(), beat.fract() * 7.0);
            if k < 1.0 {
                let own = |m: f32| (n * m).fract();
                let from = vec2(a.w * (0.05 + 0.75 * own(0.618)), a.y + a.h * (0.06 + 0.22 * own(0.754)));
                let way = vec2(6.5, 2.2) * s;
                let steps = 14;
                for i in 0..steps {
                    let back = i as f32 / steps as f32;
                    let p = from + way * (k - 0.35 * back).max(0.0);
                    let bright = (k * PI).sin() * (1.0 - back).powi(2) * l.stars;
                    art().shine(p, s * 0.16 * (1.0 - 0.6 * back), with_alpha(rgb(0xe8f2ff), bright));
                }
            }
        }
    }

    /// A parrot that flies to the right: the colours of its body, wing and wing tip.
    fn parrot(&self, p: Pen, coat: [u32; 3], beat: f32, seen: f32) {
        let c = |hex: u32| with_alpha(multiply(rgb(hex), self.light.ship), seen);
        let [body, wing, tip] = coat.map(c);
        let lift = beat.sin();
        let feather = |side: f32, dark: f32| {
            // One wing, seen from the side: up to the bend, then out to the tip.
            let (x, up) = (0.10 * side, -0.62 * lift);
            p.quad([(0.22 + x, -0.06), (-0.22 + x, -0.04), (-0.38 + x, up), (0.02 + x, up)], darker(wing, dark));
            let end = up * 1.75 + 0.12 * lift.abs();
            p.quad([(0.02 + x, up), (-0.38 + x, up), (-0.62 + x, end), (-0.50 + x, end)], darker(tip, dark));
        };
        feather(1.0, 0.70);
        p.quad([(-0.30, -0.08), (-0.30, 0.08), (-1.15, 0.14), (-1.15, 0.08)], tip);
        p.quad([(-0.25, -0.10), (-0.25, 0.10), (-0.95, 0.08), (-0.95, 0.02)], body);
        p.ellipse(0.0, 0.0, 0.40, 0.15, 0.0, body);
        p.disc(0.38, -0.06, 0.15, body);
        p.ellipse(0.43, -0.04, 0.08, 0.07, 0.0, c(0xfff6ea));
        p.triangle([(0.50, -0.12), (0.50, 0.03), (0.66, 0.05)], c(0x2c2a2e));
        p.disc(0.42, -0.08, 0.028, c(0x201c20));
        feather(0.0, 1.0);
    }

    /// Now and then, in the water behind the ship: dolphins and a whale.
    pub fn swimmers(&self) {
        self.surf();
        if self.storm {
            self.whitecaps();
            return;
        }
        let (a, s, l, t) = (self.sky, self.s, &self.light, self.t);
        let base = a.y + a.h;
        // Dolphins leap by the palm island, and by the domed city.
        let play = self.near_port(1.0).max(self.near_port(3.0));
        if play > 0.5 {
            for i in 0..3 {
                let beat = t / 4.2 - i as f32 * 0.075;
                let (n, k) = (beat.floor(), (beat - beat.floor()) * 4.0);
                if k >= 1.0 {
                    continue;
                }
                let left = (n * 0.618).fract() < 0.5;
                let start = a.w * if left { 0.03 } else { 0.70 } + (2 - i) as f32 * 1.25 * s;
                // Each jumps behind the one before, and a little nearer.
                let deeper = 0.16 * i as f32;
                let (x, y) = (start + 2.1 * s * k, base + (1.1 + deeper) * s - (k * PI).sin() * 1.25 * s);
                let turn = -0.95 * (k * PI).cos();
                // It comes out of the water and goes back in by fading, under the splash.
                let out = smoothstep(0.0, 0.16, k.min(1.0 - k));
                self.dolphin(Pen::new(vec2(x, y), s * 0.80, turn), out);
                for (at, near) in [(start, 1.0 - k * 3.0), (start + 2.1 * s, k * 3.0 - 2.0)] {
                    if near > 0.0 {
                        let r = s * (0.25 + 0.35 * (1.0 - near));
                        art().puff(
                            vec2(at, base + (1.15 + deeper) * s),
                            r * 1.8,
                            r * 0.6,
                            with_alpha(WHITE, 0.8 * near),
                        );
                    }
                }
            }
        }
        self.city_lights();
        // A whale among the ice. It comes up, blows and shows its tail.
        let cold = self.near_port(5.0);
        if cold > 0.5 {
            let k = (t / 11.0).fract() * 11.0;
            let foot = vec2(a.w * 0.735, base + 1.0 * s);
            let skin = multiply(rgb(0x6488b4), l.ship);
            if k < 4.6 {
                let up = smoothstep(0.0, 1.0, k) * (1.0 - smoothstep(3.6, 4.6, k));
                let pen = Pen::new(foot + vec2(k * 0.12 * s, 0.0), s, 0.0);
                let n = 18;
                for i in 0..n {
                    let at = |i: i32| {
                        let x = -1.0 + 2.0 * i as f32 / n as f32;
                        (x * 1.05, -0.48 * up * (1.0 - x * x).powf(0.7) * (1.0 - 0.25 * x))
                    };
                    let ((x0, y0), (x1, y1)) = (at(i), at(i + 1));
                    let (top, low) = (darker(skin, 1.35), darker(skin, 0.8));
                    pen.shaded([(x0, y0), (x1, y1), (x1, 0.0), (x0, 0.0)], [top, top, low, low]);
                }
                art().puff(pen.point(0.0, 0.02), 1.5 * s, 0.13 * s, with_alpha(WHITE, 0.45 * up));
                let blow = (1.0 - ((k - 2.0) / 0.9).abs()).max(0.0);
                for i in 0..9 {
                    let f = i as f32 / 9.0;
                    let p = pen.point(-0.45 + (f - 0.5) * 0.6 * f, -0.45 * up - 1.15 * f * blow);
                    let r = s * (0.09 + 0.22 * f);
                    art().puff(p, r, r, with_alpha(rgb(0xe6f2fa), 0.55 * blow * (1.0 - 0.6 * f)));
                }
            } else if k < 7.0 {
                let up = ((k - 4.6) / 2.4 * PI).sin();
                let pen = Pen::new(foot + vec2(1.5 * s, (1.0 - up) * 0.9 * s), s, 0.10);
                if up > 0.05 {
                    let y = |v: f32| v.min((1.0 - (1.0 - up) * 0.9) - 0.95);
                    pen.quad([(-0.11, y(0.0)), (0.11, y(0.0)), (0.05, y(-0.55)), (-0.05, y(-0.55))], skin);
                    for side in [-1.0, 1.0] {
                        let q = [
                            (0.0, y(-0.50)),
                            (side * 0.30, y(-0.80)),
                            (side * 0.66, y(-0.72)),
                            (side * 0.30, y(-0.52)),
                        ];
                        pen.quad(q, darker(skin, if side > 0.0 { 1.25 } else { 1.0 }));
                    }
                }
            }
        }
    }

    /// Waves that break here and there on the open sea in a storm: larger the nearer they are.
    fn whitecaps(&self) {
        let (s, w, l) = (self.s, self.sky.w, &self.light);
        let base = self.sky.y + self.sky.h;
        let foam = mix_color(l.far, WHITE, 0.72);
        let pen = Pen::new(Vec2::ZERO, 1.0, 0.0);
        for i in 0..34 {
            let beat = self.t * (0.22 + 0.08 * (i as f32 * 0.37).fract()) + i as f32 * 0.618;
            let (n, k) = (beat.floor(), beat.fract());
            let own = |m: f32| ((n * 7.0 + i as f32 * 3.0) * m + 0.31).fract();
            let near = own(0.754_877).powf(1.4);
            let y = base + (0.25 + 3.2 * near) * s;
            let long = (0.35 + 1.1 * near) * (0.7 + 0.6 * own(0.57)) * s;
            let x = own(0.618_034) * w + k * 0.9 * s * (0.4 + near);
            // It rises, breaks and spreads out.
            let a = (k * PI).sin().powf(1.5) * (0.35 + 0.45 * near);
            let high = long * 0.13 * (1.0 - 0.4 * k);
            let parts = 7;
            let crest = |j: i32| {
                let f = j as f32 / parts as f32 * 2.0 - 1.0;
                let bend = -high * (1.0 - f * f) * (1.0 + 0.35 * (f * 9.0 + own(0.41) * 6.0).sin());
                (x + f * long * (0.7 + 0.5 * k), y + bend)
            };
            for j in 0..parts {
                let ((x0, y0), (x1, y1)) = (crest(j), crest(j + 1));
                let foot = y + high * 0.35;
                let (c, none) = (with_alpha(foam, a), with_alpha(foam, 0.0));
                pen.shaded([(x0, y0), (x1, y1), (x1, foot), (x0, foot)], [c, c, none, none]);
            }
        }
    }

    /// Where the water meets the land: a thin bright line that comes and goes, and mist over it.
    fn surf(&self) {
        let (s, w, l) = (self.s, self.sky.w, &self.light);
        let base = self.sky.y + self.sky.h;
        let pen = Pen::new(Vec2::ZERO, 1.0, 0.0);
        let foam = |a: f32| with_alpha(mix_color(l.far, WHITE, 0.6 - 0.3 * l.moon), a);
        let (soft, none) = (foam(0.30), foam(0.0));
        pen.shaded([(0.0, base), (w, base), (w, base + 0.30 * s), (0.0, base + 0.30 * s)], [soft, soft, none, none]);
        let n = 60;
        let at = |i: i32| {
            let x = i as f32 / n as f32;
            let k = (x * 41.0 + self.t * 0.5).sin() * 0.5 + (x * 17.0 - self.t * 0.33).sin() * 0.5;
            (x * w, (0.05 + 0.035 * k) * s)
        };
        for i in 0..n {
            let ((x0, h0), (x1, h1)) = (at(i), at(i + 1));
            pen.quad([(x0, base - 0.02 * s), (x1, base - 0.02 * s), (x1, base + h1), (x0, base + h0)], foam(0.62));
        }
    }

    fn balloon(&self, p: Pen, colors: [u32; 2]) {
        let l = &self.light;
        let tint = |c: u32| mix_color(multiply(rgb(c), l.ship), l.mid, 0.16);
        let n = 8;
        // Gores: narrow at the sides, as on a ball, and drawn in at the foot.
        let half = |v: f32| {
            if v < 0.0 {
                (1.0 - v * v).sqrt()
            } else {
                (1.0 - v * v * 0.86).max(0.0).sqrt() * (1.0 - 0.28 * v)
            }
        };
        for g in 0..n {
            let edge = |g: i32| -(g as f32 / n as f32 * PI).cos();
            let (x0, x1) = (edge(g), edge(g + 1));
            let light = 0.72 + 0.42 * ((x0 + x1) / 2.0 * 0.5 + 0.5);
            let c = darker(tint(colors[(g % 2) as usize]), light);
            for i in 0..14 {
                let v = |i: i32| -1.0 + 2.05 * i as f32 / 14.0;
                let (a, b) = (v(i), v(i + 1));
                let (ha, hb) = (half(a), half(b));
                let y = |v: f32| if v < 0.0 { v } else { v * 1.05 };
                // Lighter at the crown.
                let lit = |v: f32| darker(c, 1.06 - 0.14 * v);
                let q = [(x0 * ha, y(a)), (x1 * ha, y(a)), (x1 * hb, y(b)), (x0 * hb, y(b))];
                p.shaded(q, [lit(a), lit(a), lit(b), lit(b)]);
            }
        }
        for x in [-0.22, 0.22] {
            p.line(x * 1.2, 1.05, x * 0.8, 1.55, 0.025, tint(0x5c4436));
        }
        p.rect(-0.2, 1.52, 0.4, 0.28, tint(0xa8743f));
        p.rect(-0.23, 1.50, 0.46, 0.06, tint(0x7a4c30));
    }

    fn dolphin(&self, p: Pen, out: f32) {
        let l = &self.light;
        let skin = |hex: u32| with_alpha(multiply(rgb(hex), l.ship), out);
        let (back, belly) = (skin(0x4d7894), skin(0xd5e6ee));
        let n = 14;
        // Along a gentle arch, thick in front and thin at the tail.
        let at = |i: i32| {
            let x = -1.0 + 2.0 * i as f32 / n as f32;
            let thick = 0.29 * (1.0 - x.powi(2)).max(0.0).powf(0.55) * (0.62 + 0.38 * x);
            (x, 0.16 * x * x, thick)
        };
        for i in 0..n {
            let ((x0, y0, h0), (x1, y1, h1)) = (at(i), at(i + 1));
            p.quad([(x0, y0 - h0), (x1, y1 - h1), (x1, y1 + h1), (x0, y0 + h0)], back);
            p.quad([(x0, y0 + h0 * 0.35), (x1, y1 + h1 * 0.35), (x1, y1 + h1), (x0, y0 + h0)], belly);
        }
        // The fin on its back leans backwards; one flipper; a tail like a half moon; a short beak.
        p.triangle([(-0.14, -0.14), (0.20, -0.18), (-0.20, -0.44)], back);
        p.triangle([(0.24, 0.16), (0.46, 0.14), (0.12, 0.42)], back);
        p.quad([(-0.86, 0.06), (-0.80, 0.18), (-1.20, 0.52), (-1.30, 0.44)], back);
        p.quad([(-0.86, 0.06), (-0.80, 0.18), (-1.34, 0.00), (-1.36, -0.12)], back);
        p.quad([(0.86, 0.03), (1.10, 0.15), (1.09, 0.22), (0.84, 0.24)], back);
        p.quad([(0.86, 0.17), (1.08, 0.19), (1.07, 0.24), (0.82, 0.27)], belly);
        p.disc(0.70, 0.03, 0.03, with_alpha(rgb(0x10202c), out));
    }

    fn bolt(&self) {
        let (a, s) = (self.sky, self.s);
        let (_, n) = lightning(self.t);
        let k = |i: u32| ((n * 31 + i) as f32 * 0.754_877_7).fract();
        let mut at = vec2(a.w * (0.08 + 0.84 * k(0)), a.y + a.h * 0.16);
        art().shine(at, s * 9.0, with_alpha(rgb(0xb9c8ff), 0.6 * self.flash));
        let steps = 11;
        for i in 1..=steps {
            let next = vec2(at.x + (k(i) - 0.5) * 1.6 * s, a.y + a.h * (0.16 + 0.80 * i as f32 / steps as f32));
            let c = with_alpha(rgb(0xf2f5ff), self.flash);
            draw_line(at.x, at.y, next.x, next.y, s * 0.20, with_alpha(rgb(0x9fb4ff), 0.35 * self.flash));
            draw_line(at.x, at.y, next.x, next.y, s * 0.075, c);
            if i % 4 == 2 {
                let fork = at + vec2((k(i + 20) - 0.5) * 3.2 * s, a.h * 0.13);
                draw_line(at.x, at.y, fork.x, fork.y, s * 0.045, with_alpha(c, 0.6 * self.flash));
            }
            at = next;
        }
    }

    /// The sky, the coast and the open sea.
    pub fn draw(&self) {
        let sh = shaders();
        let water =
            Area { x: 0.0, y: self.sky.y + self.sky.h, w: self.sky.w, h: self.bottom - self.sky.y - self.sky.h };
        let l = &self.light;
        let Some(m) = sh.sea.as_ref().filter(|_| self.quality != Quality::Simple) else {
            self.sky();
            self.coast();
            self.flyers();
            return self.plain_sea(water);
        };
        // First at half size into a picture of its own, for the water to reflect.
        let size = ((self.sky.w / 2.0).ceil().max(2.0) as u32, (self.sky.h / 2.0).ceil().max(2.0) as u32);
        let mut mirror = sh.mirror.borrow_mut();
        if mirror.as_ref().is_none_or(|r| r.texture.width() as u32 != size.0 || r.texture.height() as u32 != size.1) {
            let target = render_target(size.0, size.1);
            target.texture.set_filter(FilterMode::Linear);
            *mirror = Some(target);
        }
        let Some(target) = mirror.as_ref() else { return };
        let a = self.sky;
        let mut camera = Camera2D::from_display_rect(Rect::new(a.x, a.y, a.w, a.h));
        camera.render_target = Some(target.clone());
        set_camera(&camera);
        clear_background(l.low);
        self.sky();
        self.coast();
        set_default_camera();
        if self.quality == Quality::Half {
            // The coast in this picture is covered by the sharp one.
            let to = DrawTextureParams { dest_size: Some(vec2(a.w, a.h)), flip_y: true, ..Default::default() };
            draw_texture_ex(&target.texture, a.x, a.y, WHITE, to);
        } else {
            self.sky();
        }
        self.coast();
        self.flyers();

        for (name, c) in [("distant", l.far), ("nearby", l.near), ("sun", l.sun)] {
            m.set_uniform(name, four(c));
        }
        let set = 1.0 - smoothstep(0.98, 1.2, l.sun_at.y); // nothing once it's down
        let x = mix(l.sun_at.x, 0.755, l.moon);
        let rough = if self.storm { 2.2 } else { 1.0 };
        m.set_uniform("place", [x, l.sun_at.y, water.w / water.h, self.t]);
        m.set_uniform("amounts", [rough, l.moon * 0.7, water.h / a.h, if self.storm { 0.12 } else { 0.62 * set }]);
        m.set_texture("Mirror", target.texture.clone());
        gl_use_material(m);
        sheet(water, (1.0, 1.0), (0.0, 0.0), WHITE, WHITE);
        gl_use_default_material();
    }

    /// A swell in front of the ship, `y` down the window.
    pub fn swell(&self, y: f32, height: f32, len: f32, speed: f32, clear: f32, dim: f32) {
        let (w, s, l) = (self.sky.w, self.s, &self.light);
        if y > self.bottom + s {
            return;
        }
        let top = y - 2.6 * height * s - 2.0;
        let a = Area { x: 0.0, y: top, w, h: (self.bottom - top).max(1.0) };
        let (near, deep) = (darker(l.near, dim), darker(l.deep, dim));
        let Some(m) = shaders().swell.as_ref().filter(|_| self.quality != Quality::Simple) else {
            let line = |x: f32| {
                let k = x / (len * s);
                y + ((k + self.t * speed).sin() + 0.6 * (k * 0.43 - self.t * speed * 0.6).sin()) * height * s
            };
            let pen = Pen::new(Vec2::ZERO, 1.0, 0.0);
            let near = with_alpha(near, mix(clear, 1.0, 0.5));
            let step = s * 0.3;
            for i in 0..(w / step).ceil() as i32 {
                let (x0, x1) = (i as f32 * step, (i + 1) as f32 * step);
                let (y0, y1) = (line(x0), line(x1));
                pen.shaded([(x0, y0), (x1, y1), (x1, self.bottom), (x0, self.bottom)], [near, near, deep, deep]);
                draw_line(x0, y0, x1, y1, s * 0.07, with_alpha(mix_color(l.far, WHITE, 0.55), 0.8));
            }
            return;
        };
        m.set_uniform("nearby", four(near));
        m.set_uniform("deep", four(deep));
        m.set_uniform("glow", four(mix_color(l.far, l.low, 0.45)));
        m.set_uniform("shape", [height, len, speed, self.t]);
        m.set_uniform("look", [0.8 / s, clear, if self.storm { 1.5 } else { 0.8 }, 3.2]);
        gl_use_material(m);
        sheet(a, (w / s, (self.bottom - y) / s), (0.0, (top - y) / s), WHITE, WHITE);
        gl_use_default_material();
    }
}

pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Backdrop {
    /// Paper lanterns rising over the city, behind the ship, and its lights on the water.
    fn city_lights(&self) {
        let here = self.near_port(6.0);
        if here <= 0.0 {
            return;
        }
        let (a, s, t) = (self.sky, self.s, self.t);
        let base = a.y + a.h;
        for i in 0..15 {
            let k = |m: f32| (i as f32 * m + 0.37).fract();
            let (x, tint) = if i < 5 {
                // Under the wheel, in its colours.
                (0.045 + 0.02 * i as f32, [0xff5a6e, 0xffd24a, 0x5ce0c0, 0x7aa8ff, 0xffd24a][i])
            } else {
                (0.67 + 0.33 * (i as f32 - 5.0) / 10.0 + 0.01 * k(0.618), 0xffc070)
            };
            for j in 0..6 {
                let f = j as f32 / 6.0;
                let own = j as f32 * 2.1 + i as f32;
                let at = vec2(a.w * x + (t * 1.7 + own).sin() * 0.12 * s, base + (0.12 + 1.5 * f) * s);
                let wide = s * (0.22 + 0.25 * f) * (0.75 + 0.25 * (t * 2.3 + own * 1.7).sin());
                art().shine_flat(at, wide, s * 0.10, with_alpha(rgb(tint), 0.55 * here * (1.0 - f)));
            }
        }
        for i in 0..18 {
            let k = |m: f32| (i as f32 * m + 0.37).fract();
            let (near, own) = (0.5 + 0.8 * k(0.37), k(0.91));
            // From just over the roofs to the top of the window, then again.
            let up = (k(0.754_877_7) + t * 0.035 * near).fract();
            let sway = (t * (0.8 + k(0.21)) + i as f32).sin() * 0.4 * s;
            let x = (k(0.618_034) * a.w + t * 0.2 * near * s + sway).rem_euclid(a.w);
            let r = 0.24 * near * s;
            let shown = here * smoothstep(0.0, 0.15, up) * (1.0 - smoothstep(0.85, 1.0, up));
            let flicker = 0.88 + 0.12 * (t * 3.1 + own * 40.0).sin();
            let p = vec2(x, base - a.h * (0.16 + 0.84 * up));
            art().shine(p, r * 4.6, with_alpha(rgb(0xff9a3c), 0.42 * shown * flicker));
            let pen = Pen::new(p, r, (t * 0.9 + own * 20.0).sin() * 0.10);
            let (top, low) = (with_alpha(rgb(0xf0702c), shown), with_alpha(rgb(0xffe08a), shown));
            pen.shaded([(-0.72, -0.9), (0.72, -0.9), (0.52, 0.8), (-0.52, 0.8)], [top, top, low, low]);
            pen.ellipse(0.0, -0.9, 0.72, 0.26, 0.0, top);
            pen.rect(-0.30, 0.72, 0.60, 0.16, with_alpha(rgb(0xfff6d0), shown));
        }
    }

    /// What drifts in the air at each port: petals by the red gate, snow over the ice,
    /// fireflies under the castle, seeds by the windmills. In front of everything.
    pub fn air(&self) {
        if self.storm {
            return;
        }
        let here = |port: f32| self.near_port(port);
        let area = Area { x: 0.0, y: self.sky.y, w: self.sky.w, h: self.bottom - self.sky.y };
        // `count` things that fall and sway: a place, a size and a number of its own.
        let drift = |count: usize, fall: f32, wind: f32, draw: &dyn Fn(Vec2, f32, f32)| {
            for i in 0..count {
                let k = |m: f32| (i as f32 * m + 0.37).fract();
                let near = 0.5 + 0.8 * k(0.37);
                let y = (k(0.754_877_7) * area.h + self.t * fall * near * self.s).rem_euclid(area.h);
                let sway = (self.t * (0.8 + k(0.21)) + i as f32).sin() * 0.7 * self.s;
                let x = (k(0.618_034) * area.w + self.t * wind * near * self.s + sway).rem_euclid(area.w);
                draw(vec2(x, area.y + y), near, k(0.91));
            }
        };
        let snow = here(5.0);
        if snow > 0.0 {
            drift(110, 1.3, 0.5, &|p, near, _| {
                let r = 0.085 * near * self.s;
                art().puff(p, r * 1.6, r * 1.6, with_alpha(WHITE, 0.85 * snow));
            });
        }
        let petals = here(7.0);
        if petals > 0.0 {
            drift(34, 0.9, 1.4, &|p, near, own| {
                let pen = Pen::new(p, 0.13 * near * self.s, self.t * (1.0 + 2.0 * own) + own * 9.0);
                let flat = 0.3 + 0.5 * (self.t * 2.3 + own * 20.0).sin().abs();
                let c = mix_color(rgb(0xffd3df), rgb(0xf49db8), own);
                pen.ellipse(0.0, 0.0, 1.0, flat, 0.0, with_alpha(multiply(c, self.light.ship), 0.9 * petals));
            });
        }
        let seeds = here(2.0);
        if seeds > 0.0 {
            drift(22, -0.25, 1.0, &|p, near, _| {
                let r = 0.10 * near * self.s;
                art().shine(p, r * 2.0, with_alpha(rgb(0xfff0c0), 0.6 * seeds));
            });
        }
        let wings = here(8.0);
        if wings > 0.0 {
            drift(9, -0.10, 0.55, &|p, near, own| {
                // Butterflies, which open and close as they go.
                let open = 0.25 + 0.75 * (self.t * (9.0 + 4.0 * own) + own * 20.0).sin().abs();
                let hop = (self.t * 2.6 + own * 30.0).sin() * 0.25 * self.s;
                let pen = Pen::new(p + vec2(0.0, hop), 0.21 * near * self.s, 0.35 * (own - 0.5));
                let hue = [0xff9d3c, 0x57b4f0, 0xfff0b0][(own * 3.0) as usize % 3];
                let c = with_alpha(multiply(rgb(hue), self.light.ship), 0.95 * wings);
                for side in [-1.0, 1.0] {
                    pen.ellipse(0.52 * side * open, -0.28, 0.55 * open, 0.50, 0.0, c);
                    pen.ellipse(0.38 * side * open, 0.34, 0.40 * open, 0.36, 0.0, darker(c, 0.84));
                }
                pen.ellipse(0.0, 0.0, 0.09, 0.55, 0.0, with_alpha(rgb(0x3a2c28), 0.95 * wings));
            });
        }
        let flies = here(4.0);
        if flies > 0.0 {
            drift(26, 0.06, 0.12, &|p, near, own| {
                // Each glows and dims slowly.
                let a = (self.t * (0.7 + own) + own * 30.0).sin().max(0.0) * flies;
                art().shine(p, 0.42 * near * self.s, with_alpha(rgb(0xd8f060), 0.65 * a));
                art().shine(p, 0.12 * near * self.s, with_alpha(rgb(0xffffd8), a));
            });
        }
    }

    /// Lamplight from the ship on the water, in broken streaks under each lamp.
    pub fn lamplight(&self, lamps: &[Vec2], from: f32) {
        let bright = self.light.lamps;
        if bright < 0.05 {
            return;
        }
        for (n, lamp) in lamps.iter().enumerate() {
            for i in 0..12 {
                let k = i as f32 / 12.0;
                let y = from + (0.15 + 3.4 * k * k + 0.25 * k) * self.s;
                let own = i as f32 * 2.4 + n as f32;
                let x = lamp.x + (self.t * 1.9 + own).sin() * (0.10 + 0.30 * k) * self.s;
                let wide = self.s * (0.40 + 0.75 * k) * (0.75 + 0.25 * (self.t * 2.7 + own * 1.7).sin());
                let a = 0.75 * bright * (1.0 - 0.6 * k);
                art().shine_flat(vec2(x, y), wide, self.s * (0.17 + 0.14 * k), with_alpha(rgb(0xffb758), a));
            }
        }
    }
}

/// Drops where the rain strikes the water in front.
pub fn drops(area: Area, t: f32, s: f32) {
    for i in 0..46 {
        let own = i as f32 * 0.618_034;
        let beat = t * 1.6 + own * 7.0;
        let (n, k) = (beat.floor(), beat.fract());
        let x = ((own + n * 0.754_877_7).fract()) * area.w;
        let y = area.y + ((own * 3.7 + n * 0.569_84).fract()) * area.h;
        let r = s * (0.05 + 0.30 * k);
        art().puff(vec2(x, y), r * 1.7, r * 0.5, Color::new(0.85, 0.93, 1.0, 0.30 * (1.0 - k)));
    }
}

/// Rain, near and far, slanting.
pub fn rain(area: Area, t: f32, u: f32) {
    for i in 0..170 {
        let f = i as f32;
        let (x, y, k) = ((f * 0.618_034).fract(), (f * 0.754_877_7).fract(), 0.6 + 0.35 * (i % 4) as f32);
        let x = (x * area.w - t * 170.0 * u * k).rem_euclid(area.w);
        let y = area.y + (y * area.h + t * 760.0 * u * k).rem_euclid(area.h);
        let long = 17.0 * u * k;
        draw_line(x, y, x - long * 0.23, y + long, 0.9 * u * k, Color::new(0.80, 0.88, 0.96, 0.10 + 0.09 * k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_goes_round_smoothly() {
        let mut last = Light::at(0.0, false);
        for i in 1..=2 * 100 * PORTS {
            let l = Light::at(i as f32 / 100.0, false);
            assert!((l.top.r - last.top.r).abs() < 0.02 && (l.lamps - last.lamps).abs() < 0.02);
            last = l;
        }
        assert!((last.top.b - Light::at(0.0, false).top.b).abs() < 1e-3);
    }

    #[test]
    fn lightning_is_rare_and_does_not_flicker() {
        let bright: Vec<f32> = (0..60 * 120).map(|i| lightning(i as f32 / 60.0).0).collect();
        // Few beginnings of a flash in two minutes, and dark most of the time.
        let starts = bright.windows(2).filter(|w| w[0] == 0.0 && w[1] > 0.0).count();
        assert!((10..=20).contains(&starts), "{starts}");
        assert!(bright.iter().filter(|b| **b > 0.1).count() < bright.len() / 5);
    }
}
