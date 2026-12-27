//! Settings, statistics and the ship being loaded, kept in small text files:
//! %APPDATA%\MoBe Keel on Windows, ~/Library/Application Support/MoBe Keel on Mac,
//! ~/.config/MoBe Keel on Linux. KEEL_DIR picks another folder. The Android app sets it to
//! its own.

use mobe_keel::engine::{Crates, Game, Mode, Over};

/// How soon and how fast a held key repeats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Repeat {
    Slow,
    Normal,
    Fast,
}

impl Repeat {
    pub const ALL: [Repeat; 3] = [Repeat::Slow, Repeat::Normal, Repeat::Fast];

    pub fn name(self) -> &'static str {
        match self {
            Repeat::Slow => "Slow",
            Repeat::Normal => "Normal",
            Repeat::Fast => "Fast",
        }
    }

    /// Seconds before the first repeat.
    pub fn first(self) -> f32 {
        match self {
            Repeat::Slow => 0.27,
            Repeat::Normal => 0.18,
            Repeat::Fast => 0.13,
        }
    }

    /// Seconds between repeats.
    pub fn next(self) -> f32 {
        match self {
            Repeat::Slow => 0.080,
            Repeat::Normal => 0.045,
            Repeat::Fast => 0.028,
        }
    }
}

/// The colour of the ship.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Paint {
    #[default]
    Red,
    Blue,
    Green,
    Yellow,
}

impl Paint {
    pub const ALL: [Paint; 4] = [Paint::Red, Paint::Blue, Paint::Green, Paint::Yellow];

    pub fn name(self) -> &'static str {
        match self {
            Paint::Red => "Red",
            Paint::Blue => "Blue",
            Paint::Green => "Green",
            Paint::Yellow => "Yellow",
        }
    }
}

/// How much work goes into the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Detail {
    /// Full, unless this computer turns out to be too slow for it.
    Auto,
    Full,
    /// Plain shapes, for slow computers and phones.
    Light,
}

impl Detail {
    pub const ALL: [Detail; 3] = [Detail::Auto, Detail::Full, Detail::Light];

    pub fn name(self) -> &'static str {
        match self {
            Detail::Auto => "Auto",
            Detail::Full => "Full",
            Detail::Light => "Light",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub sound: bool,
    pub music: bool,
    pub sound_volume: f32, // 0 to 1
    pub music_volume: f32, // 0 to 1
    /// Off keeps the ship upright and the water still.
    pub motion: bool,
    /// Show where the crate would land, and what the lean would be.
    pub preview: bool,
    pub detail: Detail,
    pub paint: Paint,
    /// The shapes of the crates, from the next ship on.
    pub shapes: Crates,
    /// Shake the controller, or the phone.
    pub rumble: bool,
    /// Show buttons for moving the crate on a touch screen.
    pub buttons: bool,
    pub repeat: Repeat,
    pub large_text: bool,
    /// Look for a new version at the start, and install it.
    pub updates: bool,
    pub fullscreen: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            sound: true,
            music: true,
            sound_volume: 0.8,
            music_volume: 0.7,
            motion: true,
            preview: true,
            detail: Detail::Auto,
            paint: Paint::Red,
            shapes: Crates::Keel,
            rumble: true,
            buttons: true,
            repeat: Repeat::Normal,
            large_text: false,
            updates: true,
            fullscreen: false,
        }
    }
}

/// Statistics for one sea.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeaStats {
    pub ships: u32,
    pub best_score: u32,
    pub best_rows: u32,
    pub crates: u32,
    pub rows: u32,
    /// Times rows were stowed on an even keel.
    pub even: u32,
    pub capsized: u32,
    pub full: u32,
    pub seconds: u32,
}

impl SeaStats {
    /// Count a ship that's finished (or given up). True if its score is a new best.
    pub fn count(&mut self, g: &Game, seconds: f32) -> bool {
        let best = g.score > self.best_score;
        self.ships += 1;
        self.best_score = self.best_score.max(g.score);
        self.best_rows = self.best_rows.max(g.rows);
        self.crates += g.crates;
        self.rows += g.rows;
        self.even += g.even;
        self.capsized += (g.over == Some(Over::Capsized)) as u32;
        self.full += (g.over == Some(Over::Full)) as u32;
        self.seconds += seconds as u32;
        best
    }

    /// Every number with the name it has in the file.
    fn fields(&mut self) -> [(&'static str, &mut u32); 9] {
        [
            ("ships", &mut self.ships),
            ("best_score", &mut self.best_score),
            ("best_rows", &mut self.best_rows),
            ("crates", &mut self.crates),
            ("rows", &mut self.rows),
            ("even", &mut self.even),
            ("capsized", &mut self.capsized),
            ("full", &mut self.full),
            ("seconds", &mut self.seconds),
        ]
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    seas: [SeaStats; 2],
}

impl Stats {
    pub fn sea(&self, m: Mode) -> &SeaStats {
        &self.seas[m as usize]
    }

    pub fn sea_mut(&mut self, m: Mode) -> &mut SeaStats {
        &mut self.seas[m as usize]
    }
}

/// Everything as text, for the file.
pub fn to_text(s: &Settings, st: &Stats) -> String {
    let on_off = |b: bool| if b { "on" } else { "off" }.to_string();
    let mut out = String::from("# MoBe Keel settings and statistics\n");
    for (k, v) in [
        ("sound", on_off(s.sound)),
        ("music", on_off(s.music)),
        ("sound_volume", format!("{:.2}", s.sound_volume)),
        ("music_volume", format!("{:.2}", s.music_volume)),
        ("motion", on_off(s.motion)),
        ("preview", on_off(s.preview)),
        ("detail", s.detail.name().to_lowercase()),
        ("paint", s.paint.name().to_lowercase()),
        ("shapes", s.shapes.key().to_string()),
        ("rumble", on_off(s.rumble)),
        ("buttons", on_off(s.buttons)),
        ("repeat", s.repeat.name().to_lowercase()),
        ("large_text", on_off(s.large_text)),
        ("updates", on_off(s.updates)),
        ("fullscreen", on_off(s.fullscreen)),
    ] {
        out += &format!("{k}={v}\n");
    }
    for m in Mode::ALL {
        for (k, v) in st.sea(m).clone().fields() {
            out += &format!("{}.{k}={v}\n", m.key());
        }
    }
    out
}

/// Read the file. Unknown or damaged lines are ignored.
pub fn from_text(text: &str) -> (Settings, Stats) {
    let mut s = Settings::default();
    let mut st = Stats::default();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        if let Some((sea, field)) = k.split_once('.') {
            let Some(m) = Mode::from_key(sea) else { continue };
            for (name, to) in st.sea_mut(m).fields() {
                if name == field {
                    *to = v.parse().unwrap_or(0);
                }
            }
            continue;
        }
        let flag = |old: bool| match v {
            "on" => true,
            "off" => false,
            _ => old,
        };
        let level = |old: f32| v.parse::<f32>().ok().filter(|x| x.is_finite()).unwrap_or(old).clamp(0.0, 1.0);
        match k {
            "sound" => s.sound = flag(s.sound),
            "music" => s.music = flag(s.music),
            "sound_volume" => s.sound_volume = level(s.sound_volume),
            "music_volume" => s.music_volume = level(s.music_volume),
            "motion" => s.motion = flag(s.motion),
            "preview" => s.preview = flag(s.preview),
            "paint" => {
                s.paint = Paint::ALL.into_iter().find(|p| p.name().to_lowercase() == v).unwrap_or(s.paint);
            }
            "detail" if v == "simple" => s.detail = Detail::Light, // its name up to 0.3.2
            "detail" => {
                s.detail = Detail::ALL.into_iter().find(|d| d.name().to_lowercase() == v).unwrap_or(s.detail);
            }
            "shapes" => s.shapes = Crates::from_key(v).unwrap_or(s.shapes),
            "rumble" => s.rumble = flag(s.rumble),
            "buttons" => s.buttons = flag(s.buttons),
            "repeat" => {
                s.repeat = Repeat::ALL.into_iter().find(|r| r.name().to_lowercase() == v).unwrap_or(s.repeat);
            }
            "updates" => s.updates = flag(s.updates),
            "large_text" => s.large_text = flag(s.large_text),
            "fullscreen" => s.fullscreen = flag(s.fullscreen),
            _ => {}
        }
    }
    (s, st)
}

// ----- Files ---------------------------------------------------------------------

fn folder() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    if let Some(p) = var("KEEL_DIR") {
        return Some(p);
    }
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library").join("Application Support"))
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))
    };
    base.map(|b| b.join("MoBe Keel"))
}

/// Where pictures of the game go: a folder in the user's own Pictures.
pub fn pictures() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    if let Some(p) = var("KEEL_DIR") {
        return Some(p.join("pictures"));
    }
    let homes = [var("USERPROFILE"), var("OneDrive"), var("HOME")];
    let mut found = homes.into_iter().flatten().map(|h| h.join("Pictures"));
    let base = found.find(|p| p.is_dir()).or_else(folder)?;
    Some(base.join("MoBe Keel"))
}

fn read(name: &str) -> Option<String> {
    std::fs::read_to_string(folder()?.join(name)).ok()
}

/// Write beside the old file first, so that a crash can't leave half a file.
fn write(name: &str, text: &str) {
    let Some(dir) = folder() else { return };
    let _ = std::fs::create_dir_all(&dir);
    let new = dir.join(format!("{name}.new"));
    if std::fs::write(&new, text).is_ok() {
        let _ = std::fs::rename(&new, dir.join(name));
    }
}

pub fn load() -> (Settings, Stats) {
    read("stats.txt").map(|t| from_text(&t)).unwrap_or_default()
}

pub fn save(s: &Settings, st: &Stats) {
    write("stats.txt", &to_text(s, st));
}

/// The ship being loaded, so it can be picked up next time, with its loading time so far.
pub fn save_game(g: &Game, seconds: f32) {
    write("current-ship.txt", &format!("{}seconds={}\n", g.to_text(), seconds as u32));
}

pub fn load_game() -> Option<(Game, f32)> {
    let text = read("current-ship.txt")?;
    let seconds = text.lines().find_map(|l| l.strip_prefix("seconds=")?.parse::<u32>().ok()).unwrap_or(0);
    Some((Game::from_text(&text)?, seconds as f32))
}

pub fn clear_game() {
    if let Some(dir) = folder() {
        let _ = std::fs::remove_file(dir.join("current-ship.txt"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_survives_saving() {
        let s = Settings {
            sound: false,
            music: false,
            sound_volume: 0.25,
            music_volume: 0.5,
            motion: false,
            preview: false,
            detail: Detail::Light,
            paint: Paint::Green,
            shapes: Crates::Classic,
            rumble: false,
            buttons: false,
            repeat: Repeat::Fast,
            large_text: true,
            updates: false,
            fullscreen: true,
        };
        let mut st = Stats::default();
        let mut g = Game::new(Mode::Storm, Crates::Keel, 1);
        (g.score, g.rows, g.crates, g.even, g.over) = (900, 7, 40, 3, Some(Over::Capsized));
        assert!(st.sea_mut(Mode::Storm).count(&g, 61.5));
        assert!(!st.sea_mut(Mode::Storm).count(&g, 10.0));
        assert_eq!(from_text(&to_text(&s, &st)), (s, st.clone()));
        let sea = st.sea(Mode::Storm);
        assert_eq!((sea.ships, sea.best_score, sea.rows, sea.capsized, sea.seconds), (2, 900, 14, 2, 71));
        assert_eq!(st.sea(Mode::Calm), &SeaStats::default());
    }

    #[test]
    fn damaged_lines_are_ignored() {
        let (s, st) = from_text("motion=perhaps\nsound_volume=NaN\nrepeat=9\nnonsense\ncalm.ships=x\nmusic=off\n");
        assert_eq!(s, Settings { music: false, ..Default::default() });
        assert_eq!(st, Stats::default());
        assert_eq!(from_text("detail=simple\n").0.detail, Detail::Light);
    }
}
