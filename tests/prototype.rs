//! The rules were settled in the web prototype. These tests play the same games with the
//! Rust rules and expect exactly the same numbers.

use mobe_keel::engine::{extent, turned, Crates, Game, Mode, Over, OLD_H};
use mobe_keel::players;

fn show(g: &Game) -> String {
    let mut hash = 7u32;
    for c in g.hold.iter().flatten() {
        hash = hash.wrapping_mul(31).wrapping_add(c.map_or(0, |c| c.good.index() as u32 + 1 + c.id * 4));
    }
    let over = match g.over {
        None => "-",
        Some(Over::Capsized) => "capsized",
        Some(Over::Full) => "full",
    };
    format!("{} {} {} {} {} {} {}", g.score, g.rows, g.crates, g.overboard, over, g.even, g.listing)
        + &format!(" {hash}")
}

fn close(a: f32, text: &str, line: &str) {
    let b: f32 = text.parse().unwrap();
    assert!((a - b).abs() < 0.002, "{a} is not {b} in: {line}");
}

/// How the prototype turned a crate: always rounding to the right, which the game no longer does.
fn spin(g: &mut Game, d: i32) {
    let cells = turned(&g.now.cells, d);
    let wider = extent(&g.now.cells).0 - extent(&cells).0;
    let base = g.now.x + (wider + 1).div_euclid(2);
    for k in [0, -1, 1, -2, 2] {
        for u in [0, -1] {
            if g.free(&cells, base + k, g.now.y + u) {
                (g.now.x, g.now.y) = (base + k, g.now.y + u);
                g.now.cells = cells;
                return;
            }
        }
    }
}

/// The same made-up button presses as in the prototype's games.
fn play_by_hand(mode: Mode, seed: i32, game: u32) -> (Game, f32) {
    let mut g = Game::with_height(OLD_H, mode, Crates::Keel, seed);
    let mut r = game * 12345 + 1;
    let mut sum = 0.0;
    let mut random = |n: u32| {
        r = r.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (r >> 16) % n
    };
    for _ in 0..900 {
        if g.over.is_some() {
            break;
        }
        match random(12) {
            0..=2 => drop(g.shift(-1)),
            3..=5 => drop(g.shift(1)),
            6..=7 => spin(&mut g, 1),
            8 => spin(&mut g, -1),
            9..=10 => drop(g.lower()),
            _ if random(9) == 0 => drop(g.throw_over()),
            _ => {
                sum += g.lean_with();
                g.now.y = g.rest();
                g.land();
            }
        }
    }
    (g, sum)
}

#[test]
fn games_come_out_as_in_the_prototype() {
    let (mut hands, mut ships) = (0, 0);
    for line in include_str!("prototype.txt").lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split(' ').collect();
        let expected = |from: usize| [&f[from..from + 7], &f[from + 8..from + 9]].concat().join(" ");
        match f[0] {
            "hands" => {
                hands += 1;
                let (g, sum) = play_by_hand(Mode::from_key(f[1]).unwrap(), f[2].parse().unwrap(), hands);
                assert_eq!(show(&g), expected(3), "{line}");
                close(g.lean(), f[10], line);
                close(sum, f[12], line);
            }
            "player" => {
                ships += 1;
                let g = Game::with_height(OLD_H, Mode::Calm, Crates::Keel, f[1].parse().unwrap());
                let g = players::load(g, f[2].parse().unwrap(), 150);
                assert_eq!(show(&g), expected(3), "{line}");
                close(g.lean(), f[10], line);
            }
            "storm" => {
                let mut g = Game::new(Mode::Storm, Crates::Keel, 1);
                g.rows = f[1].parse().unwrap();
                close(g.pace(), f[2], line);
                for (t, text) in [1.0, 5.0, 20.0].into_iter().zip(&f[3..]) {
                    close(g.swell(t), text, line);
                }
            }
            _ => panic!("what is this? {line}"),
        }
    }
    assert_eq!((hands, ships), (60, 48));
}

/// The numbers on the "How to play" page: of 200 calm ships, 62 capsize when the lean is
/// ignored and none when it is watched.
#[test]
fn ignoring_the_lean_capsizes_ships() {
    assert_eq!(players::capsized(Crates::Keel, 200, 0.0, 400), 62);
    assert_eq!(players::capsized(Crates::Keel, 200, 1.0, 400), 0);
}

/// Classic crates play much like Keel's own, so both can share the statistics.
#[test]
fn classic_crates_are_about_as_hard() {
    let points = |shapes: Crates| {
        let ships = (0..60).map(|s| players::load_a_ship(shapes, s * 77 + 1, 1.0, 400).score);
        ships.sum::<u32>() as f32 / 60.0
    };
    let ratio = points(Crates::Classic) / points(Crates::Keel);
    assert!((0.9..1.1).contains(&ratio), "{ratio}");
    assert_eq!(players::capsized(Crates::Classic, 60, 1.0, 400), 0);
}
