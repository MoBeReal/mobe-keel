//! The panels: choosing a sea, paused, the end of a game, settings and statistics.
//! (How to play is in src/guide.rs.)
//!
//! Each panel is described as a list of widgets (where they are and what they do). The
//! same list is used to draw it, to handle clicks, and to move about in it with the
//! arrow keys or a controller, so that they always agree.

use crate::input::Menu;
use crate::picture::thousands;
use crate::play::PORT_NAMES;
use crate::settings::{Detail, Paint, Repeat};
use crate::sound::Sfx;
use crate::touch;
use crate::ui::*;
use crate::update::State;
use crate::{App, Panel, Slow};
use macroquad::prelude::*;
use mobe_keel::engine::{extent, Crates, Mode, Over};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Nothing,
    Resume,
    Begin(Mode),
    Open(Panel),
    Back,
    Quit,
    Music(bool),
    Sound(bool),
    MusicVolume,
    SoundVolume,
    Motion(bool),
    Preview(bool),
    Detail(Detail),
    Paint(Paint),
    Shapes(Crates),
    Rumble(bool),
    /// The buttons for the fingers.
    Buttons(bool),
    Repeat(Repeat),
    Large(bool),
    Updates(bool),
    /// Look for a new version now.
    Check,
    /// Get the new version that was found, on Android.
    Install,
    /// Close, and start the new version.
    Restart,
    Fullscreen(bool),
    Sea(Mode),
    ResetStats,
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Title,
    Label,
    Note,
    Value,
    Button {
        on: bool,
    },
    /// A big button with a title and a line under it. True for the main choice.
    Big(bool),
    Slider(f32),
    /// The ports in a line, and which one she is at, counting from 0.
    Voyage(usize),
    /// A choice of crates, shown by their shapes.
    Shapes(Crates, bool),
}

struct Widget {
    area: Area,
    look: Look,
    text: String,
    note: String,
    action: Action,
}

/// Lays out rows of widgets inside a panel.
struct Rows<'a> {
    ui: &'a Ui<'a>,
    x: f32,
    w: f32,
    y: f32,
    /// How far down the free room the panel is, from 0 to 1.
    down: f32,
    /// How much higher what can be pressed is: fingers need more room than a mouse.
    high: f32,
    out: Vec<Widget>,
}

const VERSION: &str = mobe_keel::VERSION;
const NOTE_SIZE: f32 = 14.5;
const SLIDER_VALUE_W: f32 = 62.0;

impl<'a> Rows<'a> {
    fn new(ui: &'a Ui, width: f32) -> Rows<'a> {
        let w = (width * ui.u).min(screen_width() - 20.0 * ui.u) - 44.0 * ui.u;
        let high = if touch::on() { 1.22 } else { 1.0 };
        Rows { ui, x: (screen_width() - w) / 2.0, w, y: 0.0, down: 0.5, high, out: Vec::new() }
    }

    /// The finished panel: as tall as its contents, and usually centred below the header.
    fn finish(mut self) -> (Area, Vec<Widget>) {
        let u = self.ui.u;
        let h = self.y + 28.0 * u;
        let room = screen_height() - self.ui.header_h;
        let y = self.ui.header_h + ((room - h) * self.down).max(6.0 * u);
        for w in &mut self.out {
            w.area.y += y + 18.0 * u;
        }
        (Area { x: self.x - 22.0 * u, y, w: self.w + 44.0 * u, h }, self.out)
    }

    fn push(&mut self, area: Area, look: Look, text: impl Into<String>, action: Action) {
        self.out.push(Widget { area, look, text: text.into(), note: String::new(), action });
    }

    fn row(&self, h: f32) -> Area {
        Area { x: self.x, y: self.y, w: self.w, h: h * self.ui.u }
    }

    fn title(&mut self, text: &str) {
        self.push(self.row(40.0), Look::Title, text, Action::Nothing);
        self.y += 48.0 * self.ui.u;
    }

    /// A paragraph of small text, wrapped to the panel's width.
    fn note(&mut self, text: &str) {
        for line in self.ui.wrap(text, self.w, NOTE_SIZE * self.ui.u) {
            self.push(self.row(21.0), Look::Note, line, Action::Nothing);
            self.y += 21.0 * self.ui.u;
        }
        self.y += 9.0 * self.ui.u;
    }

    fn big(&mut self, text: &str, note: &str, action: Action, main: bool) {
        let area = self.row(if note.is_empty() { 46.0 } else { 62.0 });
        self.y = area.y + area.h + 9.0 * self.ui.u;
        self.push(area, Look::Big(main), text, action);
        if let Some(w) = self.out.last_mut() {
            w.note = note.to_string();
        }
    }

    /// A full-width button (or several side by side).
    fn buttons(&mut self, items: &[(&str, Action, bool)]) {
        let gap = 8.0 * self.ui.u;
        let w = (self.w - gap * (items.len() as f32 - 1.0)) / items.len() as f32;
        for (i, (text, action, on)) in items.iter().enumerate() {
            let a = Area { x: self.x + i as f32 * (w + gap), w, ..self.row(34.0 * self.high) };
            self.push(a, Look::Button { on: *on }, *text, *action);
        }
        self.y += (34.0 * self.high + 8.0) * self.ui.u;
    }

    /// A label on the left and a choice of options on the right.
    fn choice(&mut self, label: &str, items: &[(&str, Action, bool)]) {
        let row = self.row(30.0 * self.high);
        // On a phone, several choices need more than half the width.
        let narrow = self.w < 420.0 * self.ui.u && items.len() > 2;
        let label_w = self.w * if narrow { 0.32 } else { 0.5 };
        self.push(Area { w: label_w, ..row }, Look::Label, label, Action::Nothing);
        let gap = 5.0 * self.ui.u;
        let w = (self.w - label_w - gap * (items.len() as f32 - 1.0)) / items.len() as f32;
        for (i, (text, action, on)) in items.iter().enumerate() {
            let a = Area { x: self.x + label_w + i as f32 * (w + gap), w, ..row };
            self.push(a, Look::Button { on: *on }, *text, *action);
        }
        self.y += row.h + 8.0 * self.ui.u;
    }

    fn on_off(&mut self, label: &str, value: bool, make: fn(bool) -> Action) {
        self.choice(label, &[("Off", make(false), !value), ("On", make(true), value)]);
    }

    /// A label, an on/off switch and a volume slider.
    fn volume(&mut self, label: &str, on: bool, make: fn(bool) -> Action, level: f32, slider: Action) {
        let (row, u) = (self.row(30.0 * self.high), self.ui.u);
        let label_w = self.w * 0.30;
        self.push(Area { w: label_w, ..row }, Look::Label, label, Action::Nothing);
        let toggle = Area { x: self.x + label_w, w: 46.0 * u, ..row };
        self.push(toggle, Look::Button { on }, if on { "On" } else { "Off" }, make(!on));
        let x = toggle.x + toggle.w + 16.0 * u;
        let a = Area { x, w: self.x + self.w - x, ..row };
        self.push(a, Look::Slider(level), format!("{}%", (level * 100.0).round()), slider);
        self.y += row.h + 8.0 * u;
    }

    /// A label with a value on the right (statistics).
    fn stat(&mut self, label: &str, value: String) {
        let row = self.row(26.0);
        self.push(Area { w: self.w * 0.6, ..row }, Look::Label, label, Action::Nothing);
        self.push(row, Look::Value, value, Action::Nothing);
        self.y += row.h + 2.0 * self.ui.u;
    }

    /// A chart of the voyage, with the name of the port she has reached.
    fn voyage(&mut self, port: u32) {
        let at = (port as usize - 1) % PORT_NAMES.len();
        let row = self.row(50.0);
        self.push(row, Look::Voyage(at), format!("Port {port}: {}", PORT_NAMES[at]), Action::Nothing);
        self.y += row.h + 8.0 * self.ui.u;
    }

    /// Which crates the next ship gets.
    fn shapes(&mut self, now: Crates, going: bool) {
        self.note(if going { "Crates, from the next ship on:" } else { "Crates:" });
        self.y -= 4.0 * self.ui.u;
        let gap = 8.0 * self.ui.u;
        let w = (self.w - gap) / 2.0;
        for (i, c) in Crates::ALL.into_iter().enumerate() {
            let a = Area { x: self.x + i as f32 * (w + gap), w, ..self.row(56.0) };
            self.push(a, Look::Shapes(c, c == now), c.name(), Action::Shapes(c));
        }
        self.y += 65.0 * self.ui.u;
    }

    fn gap(&mut self, px: f32) {
        self.y += px * self.ui.u;
    }
}

fn hours(seconds: u32) -> String {
    let minutes = seconds / 60;
    if minutes >= 60 {
        format!("{} h {} min", minutes / 60, minutes % 60)
    } else {
        format!("{minutes} min")
    }
}

impl App {
    /// The new version, once it is in place for the next start.
    fn new_version(&self) -> Option<String> {
        match self.updater.as_ref()?.state() {
            State::Ready(version) => Some(version),
            _ => None,
        }
    }

    /// The version that Android can get, and what the button for it says.
    fn found_version(&self) -> Option<(String, Action)> {
        match self.updater.as_ref()?.state() {
            State::Available(v) | State::Asking(v) => Some((format!("Update to version {v}"), Action::Install)),
            State::Downloading(v) if touch::on() => Some((format!("Getting version {v}..."), Action::Nothing)),
            _ => None,
        }
    }

    /// A button to change to it.
    fn offer_update(&self, r: &mut Rows) {
        if let Some(version) = self.new_version() {
            r.buttons(&[(&format!("Restart with version {version}"), Action::Restart, true)]);
        } else if let Some((text, action)) = self.found_version() {
            r.buttons(&[(&text, action, true)]);
        }
    }

    /// The sizes for the panel that's open: smaller if it wouldn't fit on the screen.
    fn fitted<'a>(&self, ui: &Ui<'a>) -> Ui<'a> {
        let mut fit = ui.clone();
        for _ in 0..3 {
            // The menu leaves room for the version under it.
            let edge = if self.panel == Panel::Menu { 52.0 } else { 8.0 };
            let (room, h) = (screen_height() - ui.header_h - edge * fit.u, self.widgets(&fit).0.h);
            if h <= room || h <= 0.0 {
                break;
            }
            fit = fit.scaled((room / h).max(0.3));
        }
        fit
    }

    fn widgets(&self, ui: &Ui) -> (Area, Vec<Widget>) {
        let s = &self.settings;
        let best = |m: Mode| match self.stats.sea(m).best_score {
            0 => String::new(),
            n => format!(" Best: {}.", thousands(n)),
        };
        match self.panel {
            Panel::Menu => {
                let mut r = Rows::new(ui, 460.0);
                r.title("Load her level");
                r.note("Fill the hold, row by row, without tipping the ship over.");
                let going = self.in_progress();
                if going {
                    let g = &self.play.game;
                    let note = format!("{}, {} points so far.", g.mode.name(), thousands(g.score));
                    r.big("Carry on", &note, Action::Resume, true);
                }
                r.big(
                    Mode::Calm.name(),
                    &format!("Flat water and slow crates.{}", best(Mode::Calm)),
                    Action::Begin(Mode::Calm),
                    !going,
                );
                r.big(
                    Mode::Storm.name(),
                    &format!("Waves, and a faster crane.{}", best(Mode::Storm)),
                    Action::Begin(Mode::Storm),
                    false,
                );
                r.shapes(s.shapes, going);
                r.gap(4.0);
                let all = [
                    ("How to play", Action::Open(Panel::Guide), false),
                    ("Settings", Action::Open(Panel::Settings), false),
                    ("Statistics", Action::Open(Panel::Stats), false),
                    ("Quit", Action::Quit, false),
                ];
                // On Android the Back button does that.
                r.buttons(if touch::on() { &all[..3] } else { &all });
                self.offer_update(&mut r);
                r.finish()
            }
            Panel::Pause => {
                let mut r = Rows::new(ui, 400.0);
                r.title("Paused");
                r.note("The crane is waiting for you.");
                r.voyage(self.play.game.port());
                r.big("Carry on", "", Action::Resume, true);
                r.gap(2.0);
                r.buttons(&[
                    ("How to play", Action::Open(Panel::Guide), false),
                    ("Settings", Action::Open(Panel::Settings), false),
                ]);
                r.buttons(&[("Choose another sea", Action::Open(Panel::Menu), false)]);
                self.offer_update(&mut r);
                r.finish()
            }
            Panel::Over => {
                let g = &self.play.game;
                let mut r = Rows::new(ui, 420.0);
                // High up, so that what has become of her can be seen.
                r.down = if g.over == Some(Over::Capsized) { 0.24 } else { 0.5 };
                r.title(if g.over == Some(Over::Capsized) { "Capsized!" } else { "The hold is full" });
                let rows = if g.rows == 1 { "row" } else { "rows" };
                let mut text = format!("{} points and {} {rows} stowed", thousands(g.score), g.rows);
                if g.even > 0 {
                    text += &format!(", {} {} on an even keel", g.even, if g.even == 1 { "time" } else { "times" });
                }
                text += if self.new_best { ". That is your best yet." } else { "." };
                r.note(&text);
                r.voyage(g.port());
                r.big("Load another ship", "", Action::Begin(g.mode), true);
                r.gap(2.0);
                r.buttons(&[
                    ("Another sea", Action::Open(Panel::Menu), false),
                    ("Statistics", Action::Open(Panel::Stats), false),
                ]);
                self.offer_update(&mut r);
                r.finish()
            }
            Panel::Settings => {
                let mut r = Rows::new(ui, 540.0);
                r.title("Settings");
                r.volume("Music", s.music, Action::Music, s.music_volume, Action::MusicVolume);
                r.volume("Sounds", s.sound, Action::Sound, s.sound_volume, Action::SoundVolume);
                r.gap(4.0);
                r.on_off("Motion", s.motion, Action::Motion);
                r.note("Off keeps the ship upright and the water still.");
                r.on_off("Landing preview", s.preview, Action::Preview);
                r.choice("Ship's paint", &Paint::ALL.map(|p| (p.name(), Action::Paint(p), p == s.paint)));
                r.choice("Graphics", &Detail::ALL.map(|d| (d.name(), Action::Detail(d), d == s.detail)));
                if touch::on() {
                    r.note("Light is for slower phones, and saves the battery.");
                    r.on_off("Buttons on the screen", s.buttons, Action::Buttons);
                    r.on_off("Vibration", s.rumble, Action::Rumble);
                } else {
                    r.choice("Key repeat", &Repeat::ALL.map(|k| (k.name(), Action::Repeat(k), k == s.repeat)));
                    r.on_off("Controller vibration", s.rumble, Action::Rumble);
                }
                r.choice(
                    "Text size",
                    &[("Normal", Action::Large(false), !s.large_text), ("Large", Action::Large(true), s.large_text)],
                );
                let state = self.updater.as_ref().map(|u| u.state());
                if state.is_some() {
                    let label = if touch::on() { "Look for updates" } else { "Update by itself" };
                    r.on_off(label, s.updates, Action::Updates);
                }
                if !touch::on() {
                    r.on_off("Full screen (F11)", s.fullscreen, Action::Fullscreen);
                }
                if let Some(State::Failed(why)) = &state {
                    r.note(why);
                }
                r.gap(6.0);
                // How the search for a new version is going, on the button that starts it.
                let check = state.map(|state| match state {
                    State::Idle | State::Failed(_) => ("Check for updates".to_string(), Action::Check, false),
                    State::Checking => ("Looking...".to_string(), Action::Nothing, false),
                    State::Newest => (format!("{VERSION} is the newest"), Action::Check, false),
                    State::Available(v) | State::Asking(v) => (format!("Update to {v}"), Action::Install, true),
                    State::Downloading(v) => (format!("Getting {v}..."), Action::Nothing, false),
                    State::Ready(v) => (format!("Restart with {v}"), Action::Restart, true),
                });
                let mut last: Vec<(&str, Action, bool)> = Vec::new();
                last.extend(check.as_ref().map(|(text, action, on)| (text.as_str(), *action, *on)));
                last.push(("Close", Action::Back, false));
                r.buttons(&last);
                r.finish()
            }
            Panel::Stats => {
                let mut r = Rows::new(ui, 440.0);
                r.title("Statistics");
                r.buttons(&Mode::ALL.map(|m| (m.name(), Action::Sea(m), m == self.stats_sea)));
                let t = self.stats.sea(self.stats_sea);
                let ended = |n: u32| format!("{}  ({}%)", n, (n * 100 + t.ships / 2).checked_div(t.ships).unwrap_or(0));
                r.stat("Ships loaded", thousands(t.ships));
                r.stat("Best score", thousands(t.best_score));
                r.stat("Most rows in one ship", thousands(t.best_rows));
                r.stat("Rows stowed", thousands(t.rows));
                r.stat("Stowed on an even keel", thousands(t.even));
                r.stat("Crates loaded", thousands(t.crates));
                r.stat("Capsized", ended(t.capsized));
                r.stat("Hold full", ended(t.full));
                r.stat("Time at the crane", hours(t.seconds));
                r.gap(8.0);
                let reset = if self.confirm_reset { "Press again to reset" } else { "Reset these statistics" };
                r.buttons(&[(reset, Action::ResetStats, false), ("Close", Action::Back, false)]);
                r.finish()
            }
            Panel::Guide | Panel::None => (Area { x: 0.0, y: 0.0, w: 0.0, h: 0.0 }, Vec::new()),
        }
    }

    // ----- Drawing -----------------------------------------------------------------

    pub fn draw_panel(&self, ui: &Ui, m: Vec2) {
        let ui = &self.fitted(ui);
        let u = ui.u;
        // The first menu leaves the view as it is.
        let first = self.panel == Panel::Menu && self.play.idle;
        let dim = match self.panel {
            _ if first => 0.0,
            Panel::Over => 0.24,
            _ => DIM_SCREEN.a,
        };
        // It comes up in a fifth of a second: the ship dims as the panel grows to its size.
        let come = if self.fresh && !first && self.settings.motion {
            1.0 - (1.0 - ((get_time() - self.opened) as f32 / 0.2).clamp(0.0, 1.0)).powi(3)
        } else {
            1.0
        };
        let dim = with_alpha(DIM_SCREEN, dim * come);
        draw_rectangle(0.0, ui.header_h, screen_width(), screen_height(), dim);
        let (panel, widgets) = self.widgets(ui);
        if widgets.is_empty() {
            return;
        }
        let (size, about) = (0.90 + 0.10 * come, panel.centre());
        let grow = Mat4::from_scale_rotation_translation(
            vec3(size, size, 1.0),
            Quat::IDENTITY,
            vec3(about.x * (1.0 - size), about.y * (1.0 - size), 0.0),
        );
        unsafe { get_internal_gl() }.quad_gl.push_model_matrix(grow);
        // The name of the game over the first menu, if there's room.
        let above = panel.y - ui.header_h;
        if self.panel == Panel::Menu && self.play.idle && above > 84.0 * u {
            let size = (above * 0.52).min(92.0 * u).min(screen_width() / 5.4).round();
            let (cx, cy) = (panel.centre().x, ui.header_h + above * 0.50);
            for i in 0..10 {
                let a = i as f32 * std::f32::consts::PI / 5.0;
                let (dx, dy) = (a.cos() * size * 0.055, a.sin() * size * 0.055);
                ui.title("MoBe Keel", cx + dx, cy + dy + size * 0.05, size, rgb(0x06303d));
            }
            ui.title("MoBe Keel", cx, cy + size * 0.045, size, rgb(0xd8541f));
            ui.title("MoBe Keel", cx, cy, size, HIGHLIGHT);
        }
        // The version, in the corner of the window.
        let version = format!("Version {VERSION}");
        let (x, y) = (screen_width() - 12.0 * u, screen_height() - 14.0 * u);
        ui.text_right(&version, x + 1.0 * u, y + 1.0 * u, 14.0 * u, with_alpha(BLACK, 0.6));
        ui.text_right(&version, x, y, 14.0 * u, TEXT_LIGHT);
        plate(&panel, 16.0 * u, u, PANEL);
        for (i, w) in widgets.iter().enumerate() {
            let a = &w.area;
            let mid = a.y + a.h / 2.0;
            let size = 16.0 * u;
            let over = a.contains(m) && self.focus.is_none();
            match w.look {
                Look::Title => {
                    let c = a.centre().x;
                    ui.title(&w.text, c, mid + 2.0 * u, 33.0 * u, with_alpha(BLACK, 0.45));
                    ui.title(&w.text, c, mid, 33.0 * u, HIGHLIGHT);
                }
                Look::Label => {
                    let size = ui.size_to_fit(&w.text, a.w - 6.0 * u, size);
                    ui.text_mid(&w.text, a.x, mid, size, TEXT_SOFT);
                }
                Look::Note => ui.text_mid(&w.text, a.x, mid, NOTE_SIZE * u, TEXT_LIGHT),
                Look::Value => {
                    // A fine line leads the eye from the name to the number.
                    draw_rectangle(a.x, a.y + a.h, a.w, u.max(1.0), with_alpha(TEXT_SOFT, 0.16));
                    ui.text_right(&w.text, a.x + a.w, mid, size, TEXT_LIGHT);
                }
                Look::Button { on } => {
                    let colour = match (on, over) {
                        (true, _) => BUTTON_ON,
                        (false, true) => BUTTON_HOVER,
                        (false, false) => BUTTON,
                    };
                    key(a, 7.0 * u, u, colour);
                    ui.text_fit(&w.text, a, size, TEXT_LIGHT);
                }
                Look::Shapes(crates, on) => {
                    let colour = match (on, over) {
                        (true, _) => BUTTON_ON,
                        (false, true) => BUTTON_HOVER,
                        (false, false) => BUTTON,
                    };
                    key(a, 9.0 * u, u, colour);
                    ui.text_fit(&w.text, &Area { h: 26.0 * u, y: a.y + 2.0 * u, ..*a }, size, TEXT_LIGHT);
                    // The shapes in a row, all to one scale.
                    let all: Vec<_> = crates.shapes().iter().map(|s| s.cells()).collect();
                    let wide: i32 = all.iter().map(|c| extent(c).0).sum();
                    let gaps = 0.8 * (all.len() - 1) as f32;
                    let cell = ((a.w - 20.0 * u) / (wide as f32 + gaps)).min(7.0 * u);
                    let mut x = a.centre().x - (wide as f32 + gaps) * cell / 2.0;
                    let ink = with_alpha(if on { HIGHLIGHT } else { TEXT_LIGHT }, if on { 1.0 } else { 0.75 });
                    for cells in &all {
                        let (across, down) = extent(cells);
                        let y = a.y + 39.0 * u - down as f32 * cell / 2.0;
                        for &(cx, cy) in cells {
                            let (px, py) = (x + cx as f32 * cell, y + cy as f32 * cell);
                            draw_rectangle(px, py, cell * 0.88, cell * 0.88, ink);
                        }
                        x += (across as f32 + 0.8) * cell;
                    }
                }
                Look::Big(main) => {
                    let colour = match (main, over) {
                        (true, true) => CORAL_HOVER,
                        (true, false) => CORAL,
                        (false, true) => BUTTON_HOVER,
                        (false, false) => BUTTON,
                    };
                    let ink = if main { CORAL_INK } else { TEXT_LIGHT };
                    key(a, 11.0 * u, u, colour);
                    if w.note.is_empty() {
                        ui.title(&w.text, a.centre().x, mid, 23.0 * u, ink);
                    } else {
                        ui.title(&w.text, a.centre().x, a.y + 21.0 * u, 23.0 * u, ink);
                        ui.text_fit(&w.note, &Area { y: a.y + 34.0 * u, h: 22.0 * u, ..*a }, 13.5 * u, ink);
                    }
                }
                Look::Voyage(here) => {
                    let n = PORT_NAMES.len();
                    let y = a.y + 14.0 * u;
                    let x = |i: usize| a.x + a.w * (0.08 + 0.84 * i as f32 / (n - 1) as f32);
                    for i in 0..n - 1 {
                        // Behind her the way is drawn in, and ahead it is dashed.
                        let (from, to) = (x(i) + 9.0 * u, x(i + 1) - 9.0 * u);
                        if i < here {
                            draw_rectangle(from, y - 1.0 * u, to - from, 2.0 * u, BRASS);
                        } else {
                            let dash = (to - from) / 7.0;
                            for k in [0.0, 2.0, 4.0, 6.0] {
                                let c = with_alpha(TEXT_SOFT, 0.45);
                                draw_rectangle(from + k * dash, y - 1.0 * u, dash, 2.0 * u, c);
                            }
                        }
                    }
                    for i in 0..n {
                        let (r, c) = match i {
                            i if i == here => (6.5, HIGHLIGHT),
                            i if i < here => (4.5, BRASS),
                            _ => (4.0, mix_color(SLOT, TEXT_SOFT, 0.45)),
                        };
                        rounded_rect(x(i) - r * u, y - r * u, 2.0 * r * u, 2.0 * r * u, r * u, c);
                    }
                    let name = Area { y: a.y + 26.0 * u, h: 22.0 * u, ..*a };
                    ui.text_fit(&w.text, &name, 14.0 * u, TEXT_LIGHT);
                }
                Look::Slider(level) => {
                    let track_w = a.w - SLIDER_VALUE_W * u;
                    groove(&Area { x: a.x, y: mid - 4.0 * u, w: track_w, h: 8.0 * u }, 4.0 * u, u, SLOT);
                    rounded_rect(a.x, mid - 3.0 * u, track_w * level, 6.0 * u, 3.0 * u, BUTTON_ON);
                    let knob = Area { x: a.x + track_w * level, y: mid, w: 0.0, h: 0.0 }.grown(9.0 * u);
                    key(&knob, 9.0 * u, u, rgb(0xe9dcc0));
                    ui.text_right(&w.text, a.x + a.w, mid, size, TEXT_LIGHT);
                }
            }
            if self.focus == Some(i) {
                ring(&a.grown(3.0 * u), 9.0 * u, 2.5 * u, HIGHLIGHT);
            }
        }
        unsafe { get_internal_gl() }.quad_gl.pop_model_matrix();
    }

    // ----- Mouse -------------------------------------------------------------------

    pub fn panel_press(&mut self, ui: &Ui, m: Vec2) {
        let ui = &self.fitted(ui);
        let (_, widgets) = self.widgets(ui);
        let hit = |w: &&Widget| {
            // The round end of a slider sticks out a little.
            let area = if matches!(w.look, Look::Slider(_)) { w.area.grown(8.0 * ui.u) } else { w.area };
            w.action != Action::Nothing && area.contains(m)
        };
        let Some(action) = widgets.iter().find(hit).map(|w| w.action) else { return };
        if matches!(action, Action::MusicVolume | Action::SoundVolume) {
            self.slider = Some(action);
            return self.panel_drag(ui, m);
        }
        self.sfx(Sfx::Click);
        self.act(action);
    }

    /// Dragging a volume slider.
    pub fn panel_drag(&mut self, ui: &Ui, m: Vec2) {
        let Some(slider) = self.slider else { return };
        let ui = &self.fitted(ui);
        let (_, widgets) = self.widgets(ui);
        let Some(w) = widgets.iter().find(|w| w.action == slider) else { return };
        self.set_level(slider, (m.x - w.area.x) / (w.area.w - SLIDER_VALUE_W * ui.u));
    }

    /// Set a volume, in steps of 5%.
    fn set_level(&mut self, slider: Action, level: f32) {
        let level = (level.clamp(0.0, 1.0) * 20.0).round() / 20.0;
        match slider {
            Action::MusicVolume => self.settings.music_volume = level,
            Action::SoundVolume if self.settings.sound_volume != level => {
                self.settings.sound_volume = level;
                self.sfx(Sfx::Thud(1)); // hear the new level
            }
            _ => {}
        }
    }

    // ----- Arrow keys and controllers ------------------------------------------------

    /// The main choice of the panel that's open, to start from.
    fn first_focus(&self, widgets: &[Widget]) -> Option<usize> {
        let main = widgets.iter().position(|w| w.look == Look::Big(true));
        main.or_else(|| widgets.iter().position(|w| w.action != Action::Nothing))
    }

    pub fn panel_menu(&mut self, ui: &Ui, menu: Menu) {
        if menu.back {
            return self.back();
        }
        if !menu.any() {
            return;
        }
        let (_, widgets) = self.widgets(&self.fitted(ui));
        let Some(at) = self.focus.filter(|i| *i < widgets.len()) else {
            // The first press only shows where you are, except that Enter takes the main choice.
            self.focus = self.first_focus(&widgets);
            if let (true, Some(i)) = (menu.confirm, self.focus) {
                self.sfx(Sfx::Click);
                self.act(widgets[i].action);
            }
            return;
        };
        let w = &widgets[at];
        if menu.confirm {
            if !matches!(w.look, Look::Slider(_)) {
                self.sfx(Sfx::Click);
                self.act(w.action);
            }
            return;
        }
        if let (Look::Slider(level), true) = (w.look, menu.left || menu.right) {
            self.set_level(w.action, level + if menu.right { 0.05 } else { -0.05 });
            return self.save_settings();
        }
        let (dx, dy) = (menu.right as i32 - menu.left as i32, menu.down as i32 - menu.up as i32);
        let from = w.area.centre();
        // The nearest thing in that direction, preferring what's straight ahead.
        let mut best: Option<(f32, usize)> = None;
        for (i, o) in widgets.iter().enumerate() {
            let d = o.area.centre() - from;
            let (ahead, aside) = if dy != 0 { (d.y * dy as f32, d.x.abs()) } else { (d.x * dx as f32, d.y.abs()) };
            let same_row = dy != 0 || aside < 4.0;
            if i == at || o.action == Action::Nothing || ahead < 4.0 || !same_row {
                continue;
            }
            let far = ahead * if dy != 0 { 4.0 } else { 1.0 } + aside;
            if best.is_none_or(|(b, _)| far < b) {
                best = Some((far, i));
            }
        }
        if let Some((_, i)) = best {
            self.focus = Some(i);
            self.sfx(Sfx::Tick);
        }
    }

    fn act(&mut self, action: Action) {
        if action != Action::ResetStats {
            self.confirm_reset = false;
        }
        let s = &mut self.settings;
        match action {
            Action::Nothing | Action::MusicVolume | Action::SoundVolume => {}
            Action::Resume => self.resume(),
            Action::Begin(m) => self.begin(m, None),
            Action::Open(p) => self.open(p),
            Action::Back => self.back(),
            Action::Quit => self.quit(),
            Action::Music(on) => s.music = on,
            Action::Sound(on) => s.sound = on,
            Action::Motion(on) => s.motion = on,
            Action::Preview(on) => s.preview = on,
            Action::Paint(p) => s.paint = p,
            Action::Shapes(c) => s.shapes = c,
            Action::Detail(d) => {
                s.detail = d;
                self.slow = Slow::new();
            }
            Action::Rumble(on) => {
                s.rumble = on;
                if on {
                    self.pads.rumble(0.6, 250);
                    #[cfg(target_os = "android")]
                    crate::shake_phone(0.6, 250);
                }
            }
            Action::Buttons(on) => s.buttons = on,
            Action::Repeat(r) => s.repeat = r,
            Action::Large(on) => s.large_text = on,
            Action::Updates(on) => {
                s.updates = on;
                if let (true, Some(updater)) = (on, &self.updater) {
                    updater.start();
                }
            }
            Action::Check => {
                if let Some(updater) = &self.updater {
                    updater.start();
                }
            }
            Action::Install => {
                if let Some(updater) = &self.updater {
                    updater.install();
                }
            }
            Action::Restart => {
                self.again.set(true);
                self.quit();
            }
            Action::Fullscreen(on) => self.fullscreen(on),
            Action::Sea(m) => self.stats_sea = m,
            Action::ResetStats => {
                if self.confirm_reset {
                    *self.stats.sea_mut(self.stats_sea) = Default::default();
                }
                self.confirm_reset = !self.confirm_reset;
            }
        }
        self.save_settings();
    }
}
