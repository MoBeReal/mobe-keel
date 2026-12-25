//! Sound effects and music, made in code, so the game needs no sound files.
//!
//! Each sound is generated once when the game starts and turned into a WAV file in
//! memory, which macroquad then plays. Everything here is plain Rust with no macroquad,
//! so it can be tested on its own. The tune and most sounds are those of the web
//! prototype.

use std::f32::consts::PI;

pub const RATE: f32 = 44_100.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx {
    Click,    // a button
    Tick,     // moving a crate across
    Turn,     // turning it
    Thud(u8), // a crate landing: tea, timber or iron
    Stow(u8), // one square of a row being stowed; the pitch rises along the row
    Even,     // a row stowed on an even keel
    Bell,     // a new port
    Warn,     // she's in the red
    Splash,   // a crate overboard
    Over,     // she goes over
    Thunder,  // after lightning
    Gull(u8), // one of two gulls, near a port
    Firework, // a burst over a port
    Meow,     // the ship's cat takes fright
}

impl Sfx {
    pub fn all() -> Vec<Sfx> {
        let mut all = vec![Sfx::Click, Sfx::Tick, Sfx::Turn, Sfx::Even, Sfx::Bell, Sfx::Warn, Sfx::Splash, Sfx::Over];
        all.extend([Sfx::Thunder, Sfx::Gull(0), Sfx::Gull(1), Sfx::Firework, Sfx::Meow]);
        all.extend((0..3).map(Sfx::Thud));
        all.extend((0..12).map(Sfx::Stow));
        all
    }
}

/// White noise from a small random generator (the same every run).
struct Noise(u64);

impl Noise {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
    }
}

/// A one-pole low-pass filter: keeps the low frequencies, softens the highs.
#[derive(Default)]
struct LowPass {
    y: f32,
}

impl LowPass {
    fn run(&mut self, x: f32, cutoff: f32) -> f32 {
        let a = 1.0 - (-2.0 * PI * cutoff / RATE).exp();
        self.y += a * (x - self.y);
        self.y
    }
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Triangle,
    Square,
    Saw,
}

/// Add a note: it starts at `at` seconds, fades away over `len`, and glides to the pitch
/// `to` (if that isn't 0).
#[allow(clippy::too_many_arguments)]
fn tone(out: &mut Vec<f32>, wave: Wave, freq: f32, to: f32, at: f32, len: f32, volume: f32) {
    let start = (at * RATE) as usize;
    let n = (len * RATE) as usize;
    if out.len() < start + n {
        out.resize(start + n, 0.0);
    }
    const RISE: f32 = 0.015;
    const QUIET: f32 = 0.0001;
    let mut phase = 0.0f32; // in turns
    for i in 0..n {
        let t = i as f32 / RATE;
        let f = if to > 0.0 { freq * (to / freq).powf(t / len) } else { freq };
        phase = (phase + f / RATE).fract();
        let s = match wave {
            Wave::Sine => (2.0 * PI * phase).sin(),
            Wave::Triangle => 1.0 - 4.0 * ((phase + 0.25).fract() - 0.5).abs(),
            Wave::Square => {
                if phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            Wave::Saw => 2.0 * phase - 1.0,
        };
        let level = if t < RISE {
            QUIET * (volume / QUIET).powf(t / RISE)
        } else {
            volume * (QUIET / volume).powf((t - RISE) / (len - RISE))
        };
        out[start + i] += s * level;
    }
}

/// Add a hiss that fades away, with only the sound below `cutoff`.
fn hiss(out: &mut Vec<f32>, len: f32, volume: f32, cutoff: f32) {
    let n = (len * RATE) as usize;
    if out.len() < n {
        out.resize(n, 0.0);
    }
    let mut noise = Noise(0x2545_F491_4F6C_DD1D);
    let (mut a, mut b) = (LowPass::default(), LowPass::default());
    for (i, s) in out.iter_mut().take(n).enumerate() {
        let x = noise.next() * (1.0 - i as f32 / n as f32);
        *s += b.run(a.run(x, cutoff * 1.3), cutoff * 1.3) * volume * 1.3;
    }
}

/// A voice: overtones of one note, strongest near two peaks that move as a mouth opens
/// and closes, "mee-ow".
fn meow(out: &mut Vec<f32>) {
    let len = 0.62;
    let mix = |points: &[(f32, f32)], k: f32| {
        let i = points.iter().rposition(|p| p.0 <= k).unwrap_or(0).min(points.len() - 2);
        let ((k0, a), (k1, b)) = (points[i], points[i + 1]);
        let t = ((k - k0) / (k1 - k0)).clamp(0.0, 1.0);
        a + (b - a) * t * t * (3.0 - 2.0 * t)
    };
    let mut phase = 0.0f32;
    for i in 0..(len * RATE) as usize {
        let t = i as f32 / RATE;
        let k = t / len;
        let note =
            mix(&[(0.0, 520.0), (0.30, 760.0), (0.55, 700.0), (1.0, 440.0)], k) * (1.0 + 0.012 * (t * 38.0).sin());
        let low = mix(&[(0.0, 420.0), (0.25, 620.0), (0.60, 1150.0), (1.0, 520.0)], k);
        let high = mix(&[(0.0, 1500.0), (0.25, 2700.0), (0.60, 1700.0), (1.0, 950.0)], k);
        phase = (phase + note / RATE).fract();
        let near = |f: f32, at: f32, wide: f32| (-((f - at) / wide).powi(2)).exp();
        let mut x = 0.0;
        for h in 1..=9 {
            let f = note * h as f32;
            let loud = (near(f, low, 420.0) + 0.45 * near(f, high, 520.0) + 0.05) / (h as f32).sqrt();
            x += loud * (phase * h as f32 * 2.0 * PI).sin();
        }
        let level = (t / 0.09).min(1.0) * ((1.0 - k) / 0.42).min(1.0).powf(1.4);
        out.push(x * level * 0.075);
    }
}

/// Distant thunder: low noise that rolls, swelling a few times as it dies away.
fn rumble(out: &mut Vec<f32>) {
    let len = 3.4;
    let mut noise = Noise(0x1234_5678_9ABC_DEF1);
    let (mut a, mut b) = (LowPass::default(), LowPass::default());
    for i in 0..(len * RATE) as usize {
        let t = i as f32 / RATE;
        let roll = 0.62 + 0.38 * (t * 5.3 + (t * 2.1).sin() * 1.7).sin();
        let level = (t / 0.12).min(1.0) * (-t * 1.05).exp() * (1.0 - t / len) * roll;
        let x = b.run(a.run(noise.next(), 150.0), 150.0);
        out.push((x * level * 4.5).clamp(-0.7, 0.7));
    }
}

/// The water, as a loop without a seam: `rain` adds rain and wind for the storm.
pub fn render_sea(rain: bool) -> Vec<f32> {
    // The end is mixed over the beginning, so that one runs into the other.
    let (len, blend) = ((12.0 * RATE) as usize, (1.5 * RATE) as usize);
    let mut noise = Noise(0x0DDB_1A5E_5BAD_5EED);
    let (mut a, mut b, mut c, mut d) = Default::default();
    let mut long: Vec<f32> = Vec::with_capacity(len + blend);
    let turns = |t: f32, n: f32| (t * n * 2.0 * PI / 12.0).sin();
    for i in 0..len + blend {
        let t = i as f32 / RATE;
        let x = noise.next();
        // Waves come and go, a whole number of times in the loop.
        let wave = 0.5 + 0.5 * turns(t, 3.0) * (0.75 + 0.25 * turns(t, 1.0));
        let wash = LowPass::run(&mut b, LowPass::run(&mut a, x, 420.0), 900.0) * (0.35 + 0.65 * wave * wave);
        let weather = if rain {
            let drops = (x - LowPass::run(&mut c, x, 2600.0)) * 0.10;
            let wind = LowPass::run(&mut d, x, 170.0) * (1.1 + 0.6 * turns(t, 2.0));
            drops + wind
        } else {
            0.0
        };
        long.push(wash + weather);
    }
    let mut out = long[..len].to_vec();
    for i in 0..blend {
        // Equal power, so that it's as loud there as elsewhere.
        let k = i as f32 / blend as f32 * PI / 2.0;
        out[i] = long[i] * k.sin() + long[len + i] * k.cos();
    }
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    out.iter().map(|s| s * 0.5 / peak).collect()
}

/// Generate a sound effect as samples between -1 and 1.
pub fn render(sfx: Sfx) -> Vec<f32> {
    let mut out = Vec::new();
    let o = &mut out;
    match sfx {
        Sfx::Click => tone(o, Wave::Triangle, 620.0, 0.0, 0.0, 0.05, 0.10),
        Sfx::Tick => tone(o, Wave::Triangle, 300.0, 0.0, 0.0, 0.05, 0.10),
        Sfx::Turn => tone(o, Wave::Triangle, 420.0, 520.0, 0.0, 0.07, 0.11),
        Sfx::Thud(good) => {
            let f = [170.0, 130.0, 85.0][good.min(2) as usize];
            tone(o, Wave::Sine, f, 50.0, 0.0, 0.18, 0.5);
            if good == 2 {
                tone(o, Wave::Square, 910.0, 0.0, 0.0, 0.25, 0.04);
            }
            hiss(o, 0.08, 0.2, 700.0);
        }
        Sfx::Stow(x) => {
            const STEPS: [i32; 12] = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24, 26];
            let f = 330.0 * 2f32.powf(STEPS[x as usize % 12] as f32 / 12.0);
            tone(o, Wave::Triangle, f, 0.0, 0.0, 0.22, 0.18);
        }
        Sfx::Even => {
            tone(o, Wave::Triangle, 784.0, 0.0, 0.0, 0.4, 0.18);
            tone(o, Wave::Triangle, 1175.0, 0.0, 0.12, 0.5, 0.16);
        }
        Sfx::Bell => {
            for at in [0.0, 0.32] {
                tone(o, Wave::Sine, 880.0, 0.0, at, 0.9, 0.2);
                tone(o, Wave::Sine, 2217.0, 0.0, at, 0.5, 0.06);
            }
        }
        Sfx::Warn => tone(o, Wave::Saw, 150.0, 110.0, 0.0, 0.5, 0.25),
        Sfx::Splash => hiss(o, 0.7, 0.55, 1500.0),
        Sfx::Over => {
            tone(o, Wave::Saw, 220.0, 45.0, 0.0, 1.4, 0.3);
            hiss(o, 1.8, 0.55, 900.0);
        }
        Sfx::Thunder => rumble(o),
        Sfx::Meow => meow(o),
        Sfx::Gull(which) => {
            // Each cry rises quickly and falls away.
            let (f, cries): (f32, &[f32]) =
                [(1250.0, &[0.0, 0.34, 0.62][..]), (1010.0, &[0.0, 0.42][..])][which as usize % 2];
            for (i, &at) in cries.iter().enumerate() {
                let f = f * (1.0 - 0.05 * i as f32);
                tone(o, Wave::Triangle, f * 0.80, f * 1.12, at, 0.09, 0.05);
                tone(o, Wave::Triangle, f * 1.12, f * 0.70, at + 0.06, 0.30, 0.09);
                tone(o, Wave::Sine, f * 2.24, f * 1.40, at + 0.06, 0.22, 0.025);
            }
        }
        Sfx::Firework => {
            tone(o, Wave::Sine, 95.0, 42.0, 0.0, 0.45, 0.32);
            hiss(o, 0.35, 0.28, 650.0);
            // Then it crackles.
            let mut noise = Noise(0x9E37_79B9_7F4A_7C15);
            for i in 0..26 {
                let at = 0.28 + 0.9 * (i as f32 + noise.next() * 0.5).max(0.0) / 26.0;
                tone(o, Wave::Triangle, 1900.0 + 900.0 * noise.next(), 700.0, at, 0.03, 0.035 * (1.4 - at));
            }
        }
    }
    // Fade the last few milliseconds, so that nothing ends with a click.
    let fade = ((0.004 * RATE) as usize).min(out.len());
    let len = out.len();
    for i in 0..fade {
        out[len - 1 - i] *= i as f32 / fade as f32;
    }
    out
}

/// Package samples as a 16-bit mono WAV file.
pub fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // format chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&(RATE as u32).to_le_bytes());
    out.extend_from_slice(&(RATE as u32 * 2).to_le_bytes()); // bytes per second
    out.extend_from_slice(&2u16.to_le_bytes()); // bytes per sample
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

// ---------------------------------------------------------------------------
// The music: soft held chords with one or two long notes a bar. Calm on purpose.
//
// The tune is 16 bars long and is played three times, the third time with the chords
// alone. Every note is written into a circular buffer: one that rings past the end
// carries on at the start, so the loop has no seam.
// ---------------------------------------------------------------------------

/// Seconds a bar.
const BAR: f64 = 3.2;
const TIMES: usize = 3;
const D4: f64 = 293.66;

/// The tune: for the start and the middle of each bar, a note in semitones above D.
const TUNE: [[Option<i32>; 2]; 16] = [
    [Some(7), Some(4)],
    [Some(9), None],
    [Some(7), Some(2)],
    [Some(4), None],
    [Some(2), Some(5)],
    [Some(9), Some(7)],
    [Some(4), None],
    [None, None],
    [Some(12), Some(9)],
    [Some(7), None],
    [Some(5), Some(7)],
    [Some(4), None],
    [Some(2), Some(4)],
    [Some(5), Some(2)],
    [Some(0), None],
    [None, None],
];

/// The chord held through each bar, in semitones above the D below.
const CHORDS: [[i32; 3]; 8] =
    [[0, 7, 16], [-3, 4, 12], [-7, 0, 9], [-5, 2, 11], [-10, -3, 5], [-5, 2, 11], [0, 7, 16], [0, 7, 14]];

/// Add a sine note into the loop, wrapping past the end. `level` gives its loudness over
/// time (in seconds).
fn add_note(buf: &mut [f32], at: f64, freq: f64, len: f64, level: impl Fn(f64) -> f64) {
    let start = (at * RATE as f64).round() as usize;
    let w = 2.0 * std::f64::consts::PI * freq / RATE as f64;
    let (step_s, step_c) = w.sin_cos();
    let (mut s, mut c) = (0.0f64, 1.0f64); // turning a point is faster than calling sin()
    for k in 0..(len * RATE as f64) as usize {
        let i = (start + k) % buf.len();
        buf[i] += (s * level(k as f64 / RATE as f64)) as f32;
        (s, c) = (s * step_c + c * step_s, c * step_c - s * step_s);
    }
}

/// The music as one seamless loop, about two and a half minutes long.
pub fn render_music() -> Vec<f32> {
    let bars = TUNE.len() * TIMES;
    let mut buf = vec![0.0f32; (bars as f64 * BAR * RATE as f64).round() as usize];
    let pitch = |base: f64, semitones: i32| base * 2f64.powf(semitones as f64 / 12.0);
    for bar in 0..bars {
        let at = bar as f64 * BAR;
        for note in CHORDS[bar % CHORDS.len()] {
            // Swells up and dies away, overlapping the next chord.
            let len = BAR * 1.3;
            let level = move |t: f64| if t < len * 0.35 { t / (len * 0.35) } else { (len - t) / (len * 0.65) };
            add_note(&mut buf, at, pitch(D4 / 2.0, note), len, |t| 0.035 * level(t));
        }
        if bar / TUNE.len() == TIMES - 1 {
            continue;
        }
        for (half, note) in TUNE[bar % TUNE.len()].iter().enumerate() {
            let Some(note) = note else { continue };
            let at = at + half as f64 * BAR / 2.0;
            // A soft chime: the note, and a little of its octave.
            for (times, loud, len) in [(1.0, 0.055, 3.0), (2.0, 0.0099, 1.6)] {
                let fade = (0.0001f64 / loud).ln() / (len - 0.06);
                let level = move |t: f64| if t < 0.06 { t / 0.06 } else { ((t - 0.06) * fade).exp() };
                let end = |t: f64| ((len - t) / 0.02).min(1.0);
                add_note(&mut buf, at, pitch(D4, *note) * times, len, |t| loud * level(t) * end(t));
            }
        }
    }
    let peak = buf.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    for s in buf.iter_mut() {
        *s *= 0.5 / peak;
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_sane() {
        for sfx in Sfx::all() {
            let s = render(sfx);
            assert!(s.iter().all(|v| v.is_finite()), "{sfx:?} has bad samples");
            let peak = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(peak > 0.05 && peak <= 0.8, "{sfx:?} peak {peak}");
            assert!(s.last().unwrap().abs() < 1e-3 && s[0].abs() < 0.02, "{sfx:?} clicks");
        }
    }

    #[test]
    fn the_sea_loops_without_a_seam() {
        for rain in [false, true] {
            let m = render_sea(rain);
            let biggest_step = m.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
            assert!((m[0] - m[m.len() - 1]).abs() <= biggest_step);
            for part in m.chunks(RATE as usize) {
                let rms = (part.iter().map(|v| v * v).sum::<f32>() / part.len() as f32).sqrt();
                assert!((0.01..0.3).contains(&rms), "rain {rain}: {rms}");
            }
        }
    }

    #[test]
    fn wav_header_is_valid() {
        let bytes = wav(&render(Sfx::Tick));
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..16], b"WAVEfmt ");
        let data_len = u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize;
        assert_eq!(bytes.len(), 44 + data_len);
    }

    #[test]
    fn the_music_loops_without_a_seam_and_is_never_silent() {
        let m = render_music();
        assert!((m.len() as f32 / RATE - 153.6).abs() < 0.01);
        let biggest_step = m.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
        assert!((m[0] - m[m.len() - 1]).abs() <= biggest_step);
        // No sudden jumps anywhere: nothing in it should click.
        assert!(biggest_step < 0.08, "a jump of {biggest_step}");
        for part in m.chunks(RATE as usize) {
            let rms = (part.iter().map(|v| v * v).sum::<f32>() / part.len() as f32).sqrt();
            assert!(rms > 0.02, "a silent second: {rms}");
        }
    }
}
