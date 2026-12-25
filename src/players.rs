//! Simulated players, for testing how the rules play. They look at every place the crate
//! could go and take the tidiest one. `mind_the_lean` is how much they care about the lean:
//! 0 ignores it and 1 watches it.

use crate::engine::{extent, steadiness, turned, Cells, Crates, Game, Mode, Over, W};

struct Choice {
    value: f64,
    cells: Cells,
    x: i32,
}

fn choose(g: &Game, mind_the_lean: f64) -> Option<Choice> {
    let mut best: Option<Choice> = None;
    let mut seen: Vec<Cells> = Vec::new();
    for turn in 0..4 {
        let cells = turned(&g.now.cells, turn);
        let mut key = cells.clone();
        key.sort();
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let (w, h) = extent(&cells);
        for x in 0..=W as i32 - w {
            let mut y = -h;
            while g.free(&cells, x, y + 1) {
                y += 1;
            }
            let value = judge(g, &cells, x, y, mind_the_lean);
            if best.as_ref().is_none_or(|b| value < b.value) {
                best = Some(Choice { value, cells: cells.clone(), x });
            }
        }
    }
    best
}

/// How bad a place is: holes, bumps, height and (perhaps) the lean.
fn judge(g: &Game, cells: &Cells, x: i32, y: i32, mind_the_lean: f64) -> f64 {
    let mut hold: Vec<[i32; W]> = g.hold.iter().map(|r| r.map(|c| c.map_or(0, |c| c.good.weight()))).collect();
    let mut over = 0;
    for &(a, b) in cells {
        if y + b < 0 {
            over += 1;
        } else {
            hold[(y + b) as usize][(x + a) as usize] = g.now.good.weight();
        }
    }
    hold.retain(|r| r.contains(&0));
    let full = g.hold.len() - hold.len();
    let mut force = 0.0;
    let mut holes = 0;
    let mut heights = Vec::new();
    for col in 0..W {
        let mut top = None;
        for (j, row) in hold.iter().enumerate() {
            force += row[col] as f64 * (col as f64 - (W as f64 - 1.0) / 2.0);
            if row[col] > 0 {
                top.get_or_insert(j);
            } else if top.is_some() {
                holes += 1;
            }
        }
        heights.push(top.map_or(0, |t| hold.len() - t) as f64);
    }
    let bumps: f64 = heights.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
    let tall: f64 = heights.iter().map(|h| h * h).sum();
    let steady = steadiness(g.rows) as f64 + 2.0 * full as f64;
    let lean = (force / steady).abs();
    let lean = lean * 4.0 + if lean > 1.0 { 40.0 + 60.0 * (lean - 1.0) } else { 0.0 };
    over as f64 * 1000.0 + holes as f64 * 4.0 + bumps * 0.7 + tall * 0.06 - full as f64 * 8.0 + mind_the_lean * lean
}

/// Load one calm ship, for at most `most` crates.
pub fn load_a_ship(shapes: Crates, seed: i32, mind_the_lean: f64, most: u32) -> Game {
    load(Game::new(Mode::Calm, shapes, seed), mind_the_lean, most)
}

/// Load this ship, until it has had `most` crates.
pub fn load(mut g: Game, mind_the_lean: f64, most: u32) -> Game {
    while g.over.is_none() && g.crates < most {
        let Some(c) = choose(&g, mind_the_lean) else { break };
        g.now.y = -extent(&c.cells).1;
        (g.now.cells, g.now.x) = (c.cells, c.x);
        g.now.y = g.rest();
        g.land();
    }
    g
}

/// How many of `ships` capsize when loaded by such a player.
pub fn capsized(shapes: Crates, ships: i32, mind_the_lean: f64, most: u32) -> usize {
    (0..ships).filter(|s| load_a_ship(shapes, s * 77 + 1, mind_the_lean, most).over == Some(Over::Capsized)).count()
}
