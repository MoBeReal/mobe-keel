// The game's icon, drawn pixel by pixel: a ship seen from the end, leaning a little, with
// crates in her hold, on a teal sea. Used for the window (src/main.rs) and, on Windows,
// for the .exe file itself (build.rs includes this file). Plain Rust only, so both can
// use it.

/// RGBA pixels (4 bytes each, rows from the top) of a `size` x `size` icon.
pub fn icon_pixels(size: usize) -> Vec<u8> {
    // Each pixel is the average of 4 x 4 samples, for smooth edges.
    const N: usize = 4;
    let mut px = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let mut sum = [0u32; 4];
            for i in 0..N * N {
                let at = |p: usize, k: usize| (p as f32 + (k as f32 + 0.5) / N as f32) / size as f32;
                if let Some(rgb) = colour_at(at(x, i % N), at(y, i / N)) {
                    for (s, c) in sum.iter_mut().zip(rgb) {
                        *s += c as u32;
                    }
                    sum[3] += 1;
                }
            }
            let n = sum[3].max(1);
            px.extend([sum[0] / n, sum[1] / n, sum[2] / n, sum[3] * 255 / (N * N) as u32].map(|v| v as u8));
        }
    }
    px
}

fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn shade(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| (v * k).min(255.0))
}

/// The picture: the colour at (u, v), each from 0 to 1. None outside the rounded square.
fn colour_at(u: f32, v: f32) -> Option<[u8; 3]> {
    let (cu, cv) = ((u - 0.5).abs(), (v - 0.5).abs());
    let r = 0.18;
    if cu > 0.5 - r && cv > 0.5 - r && (cu - (0.5 - r)).hypot(cv - (0.5 - r)) > r {
        return None;
    }
    Some(paint(u, v).map(|c| c.clamp(0.0, 255.0) as u8))
}

fn paint(u: f32, v: f32) -> [f32; 3] {
    // Water in front of the bottom of the hull, with foam along it.
    let wave = 0.80 + 0.018 * (u * 16.0).sin();
    if v > wave {
        if v < wave + 0.016 {
            return [226.0, 246.0, 250.0];
        }
        return blend([22.0, 122.0, 146.0], [5.0, 48.0, 66.0], (v - wave) / 0.2);
    }
    // Turned about the middle: she leans.
    let (s, c) = (0.14f32.sin(), 0.14f32.cos());
    let (du, dv) = (u - 0.5, v - 0.56);
    let (x, y) = (du * c + dv * s, dv * c - du * s);
    let half = if y < 0.10 { 0.37 - 0.05 * (y + 0.24) } else { 0.353 - (y - 0.10).powi(2) * 3.2 };
    if x.abs() < 0.24 && (-0.36..0.17).contains(&y) {
        // Four squares across: 0.12 each. Crates of timber, tea and iron.
        let (col, row) = ((x + 0.24) / 0.12, (0.17 - y) / 0.12);
        let (main, dark) = match (col as i32, row as i32) {
            (0..=1, 0) | (0, 1) => ([226.0, 124.0, 62.0], [150.0, 68.0, 26.0]),
            (2..=3, 0) | (1..=2, 1) => ([250.0, 214.0, 116.0], [186.0, 136.0, 38.0]),
            (3, 1..=2) => ([160.0, 182.0, 202.0], [78.0, 102.0, 124.0]),
            _ => {
                return blend([24.0, 70.0, 86.0], [8.0, 30.0, 40.0], (y + 0.36) / 0.4 + 0.5 * (x.abs() / 0.24).powi(4))
            }
        };
        // Raised: light along the top and left, dark along the bottom and right.
        let (a, b) = (col.fract(), 1.0 - row.fract());
        let edge = a.min(b).min(1.0 - a).min(1.0 - b);
        return if edge < 0.045 {
            shade(dark, 0.55)
        } else if edge < 0.14 {
            if a.min(b) < (1.0 - a).min(1.0 - b) {
                blend(main, [255.0; 3], 0.45)
            } else {
                dark
            }
        } else {
            blend(blend(main, [255.0; 3], 0.10), blend(main, dark, 0.25), b)
        };
    }
    if x.abs() < 0.275 && (-0.36..0.205).contains(&y) {
        return blend([176.0, 116.0, 74.0], [104.0, 62.0, 40.0], if x > 0.0 { 0.8 } else { 0.25 });
    }
    if (-0.24..0.36).contains(&y) && x.abs() < half {
        // Round-sided: brightest a little in from the edge.
        let k = (half - x.abs()) / 0.095;
        let round = 0.70 + 0.42 * (1.0 - (k - 0.45).abs() * 1.7).clamp(0.0, 1.0);
        return if y < -0.20 {
            shade([255.0, 243.0, 230.0], 0.85 + 0.15 * round)
        } else {
            shade([255.0, 92.0, 56.0], round * (1.0 - 0.5 * (y - 0.05).max(0.0)))
        };
    }
    let sea = 0.62 + 0.012 * (u * 20.0).sin();
    if v > sea {
        return blend([92.0, 200.0, 214.0], [28.0, 130.0, 156.0], (v - sea) / 0.18);
    }
    let sky = blend([70.0, 170.0, 222.0], [226.0, 246.0, 240.0], v / 0.62);
    let sun = (u - 0.83).hypot(v - 0.17);
    if sun < 0.075 {
        return [255.0, 238.0, 160.0];
    }
    blend(sky, [255.0, 244.0, 196.0], 0.75 * (1.0 - (sun - 0.075) / 0.22).max(0.0).powi(2))
}

/// A Windows .ico file holding the icon at several sizes (uncompressed 32-bit images).
#[allow(dead_code)] // used by build.rs, not by the game itself
pub fn ico_file(sizes: &[usize]) -> Vec<u8> {
    let images: Vec<Vec<u8>> = sizes
        .iter()
        .map(|&size| {
            let rgba = icon_pixels(size);
            let mut img = Vec::new();
            // BITMAPINFOHEADER; the height counts the image and its mask, hence * 2.
            img.extend_from_slice(&40u32.to_le_bytes());
            img.extend_from_slice(&(size as i32).to_le_bytes());
            img.extend_from_slice(&(size as i32 * 2).to_le_bytes());
            img.extend_from_slice(&1u16.to_le_bytes());
            img.extend_from_slice(&32u16.to_le_bytes());
            img.extend_from_slice(&[0u8; 24]);
            // Pixels bottom row first, as blue-green-red-alpha.
            for y in (0..size).rev() {
                for x in 0..size {
                    let i = (y * size + x) * 4;
                    img.extend_from_slice(&[rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
                }
            }
            // The (unused) transparency mask: one bit per pixel, rows padded to 4 bytes.
            let row_bytes = size.div_ceil(32) * 4;
            img.extend(std::iter::repeat_n(0u8, row_bytes * size));
            img
        })
        .collect();
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len();
    for (&size, img) in sizes.iter().zip(&images) {
        let dim = if size >= 256 { 0 } else { size as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(img.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += img.len();
    }
    for img in images {
        out.extend(img);
    }
    out
}
