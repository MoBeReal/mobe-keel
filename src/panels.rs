//! The panels: choosing a sea, paused, the end of a game, settings and statistics.
//! (How to play is in src/guide.rs.)
//!
//! Each panel is described as a list of widgets (where they are and what they do). The
//! same list is used to draw it, to handle clicks, and to move about in it with the
//! arrow keys or a controller, so that they always agree.

use crate::input::Menu;
use crate::picture::thousands;
use crate::settings::Repeat;
use crate::sound::Sfx;
use crate::ui::*;
use crate::{App, Panel};
use macroquad::prelude::*;
use mobe_keel::engine::{Mode, Over};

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
    Rumble(bool),
    Repeat(Repeat),
    Large(bool),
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
    out: Vec<Widget>,
}

const NOTE_SIZE: f32 = 14.5;
const SLIDER_VALUE_W: f32 = 62.0;

impl<'a> Rows<'a> {
    fn new(ui: &'a Ui, width: f32) -> Rows<'a> {
        let w = (width * ui.u).min(screen_width() - 20.0 * ui.u) - 44.0 * ui.u;
        Rows { ui, x: (screen_width() - w) / 2.0, w, y: 0.0, out: Vec::new() }
    }

    /// The finished panel: as tall as its contents, centred below the header.
    fn finish(mut self) -> (Area, Vec<Widget>) {
        let u = self.ui.u;
        let h = self.y + 28.0 * u;
        let room = screen_height() - self.ui.header_h;
        let y = self.ui.header_h + ((room - h) / 2.0).max(6.0 * u);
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
            let a = Area { x: self.x + i as f32 * (w + gap), w, ..self.row(34.0) };
            self.push(a, Look::Button { on: *on }, *text, *action);
        }
        self.y += 42.0 * self.ui.u;
    }

    /// A label on the left and a choice of options on the right.
    fn choice(&mut self, label: &str, items: &[(&str, Action, bool)]) {
        let row = self.row(30.0);
        let label_w = self.w * 0.5;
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
        let (row, u) = (self.row(30.0), self.ui.u);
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
                r.gap(4.0);
                r.buttons(&[
                    ("How to play", Action::Open(Panel::Guide), false),
                    ("Settings", Action::Open(Panel::Settings), false),
                ]);
                r.buttons(&[("Statistics", Action::Open(Panel::Stats), false), ("Quit", Action::Quit, false)]);
                r.finish()
            }
            Panel::Pause => {
                let mut r = Rows::new(ui, 400.0);
                r.title("Paused");
                r.note("The crane is waiting for you.");
                r.big("Carry on", "", Action::Resume, true);
                r.gap(2.0);
                r.buttons(&[
                    ("How to play", Action::Open(Panel::Guide), false),
                    ("Settings", Action::Open(Panel::Settings), false),
                ]);
                r.buttons(&[("Choose another sea", Action::Open(Panel::Menu), false)]);
                r.finish()
            }
            Panel::Over => {
                let g = &self.play.game;
                let mut r = Rows::new(ui, 420.0);
                r.title(if g.over == Some(Over::Capsized) { "Capsized!" } else { "The hold is full" });
                let rows = if g.rows == 1 { "row" } else { "rows" };
                let mut text = format!("{} points and {} {rows} stowed", thousands(g.score), g.rows);
                if g.even > 0 {
                    text += &format!(", {} {} on an even keel", g.even, if g.even == 1 { "time" } else { "times" });
                }
                text += if self.new_best { ". That is your best yet." } else { "." };
                r.note(&text);
                r.big("Load another ship", "", Action::Begin(g.mode), true);
                r.gap(2.0);
                r.buttons(&[
                    ("Another sea", Action::Open(Panel::Menu), false),
                    ("Statistics", Action::Open(Panel::Stats), false),
                ]);
                r.finish()
            }
            Panel::Settings => {
                let mut r = Rows::new(ui, 540.0);
                r.title("Settings");
                r.volume("Music", s.music, Action::Music, s.music_volume, Action::MusicVolume);
                r.volume("Sounds", s.sound, Action::Sound, s.sound_volume, Action::SoundVolume);
                r.gap(4.0);
                r.on_off("Motion", s.motion, Action::Motion);
                r.note("Off keeps the ship upright and the water still. The needle still shows the lean.");
                r.on_off("Landing preview", s.preview, Action::Preview);
                r.choice("Key repeat", &Repeat::ALL.map(|k| (k.name(), Action::Repeat(k), k == s.repeat)));
                r.on_off("Controller vibration", s.rumble, Action::Rumble);
                r.choice(
                    "Text size",
                    &[("Normal", Action::Large(false), !s.large_text), ("Large", Action::Large(true), s.large_text)],
                );
                r.on_off("Full screen (F11)", s.fullscreen, Action::Fullscreen);
                r.gap(6.0);
                r.buttons(&[("Close", Action::Back, false)]);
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
        let u = ui.u;
        draw_rectangle(0.0, ui.header_h, screen_width(), screen_height(), DIM_SCREEN);
        let (panel, widgets) = self.widgets(ui);
        if widgets.is_empty() {
            return;
        }
        rounded_rect(panel.x, panel.y, panel.w, panel.h, 14.0 * u, PANEL);
        for (i, w) in widgets.iter().enumerate() {
            let a = &w.area;
            let mid = a.y + a.h / 2.0;
            let size = 16.0 * u;
            let over = a.contains(m) && self.focus.is_none();
            match w.look {
                Look::Title => ui.title(&w.text, a.centre().x, mid, 33.0 * u, HIGHLIGHT),
                Look::Label => {
                    let size = ui.size_to_fit(&w.text, a.w - 6.0 * u, size);
                    ui.text_mid(&w.text, a.x, mid, size, TEXT_SOFT);
                }
                Look::Note => ui.text_mid(&w.text, a.x, mid, NOTE_SIZE * u, TEXT_LIGHT),
                Look::Value => ui.text_right(&w.text, a.x + a.w, mid, size, TEXT_LIGHT),
                Look::Button { on } => {
                    let colour = match (on, over) {
                        (true, _) => BUTTON_ON,
                        (false, true) => BUTTON_HOVER,
                        (false, false) => BUTTON,
                    };
                    rounded_rect(a.x, a.y, a.w, a.h, 6.0 * u, colour);
                    ui.text_fit(&w.text, a, size, TEXT_LIGHT);
                }
                Look::Big(main) => {
                    let colour = match (main, over) {
                        (true, true) => CORAL_HOVER,
                        (true, false) => CORAL,
                        (false, true) => BUTTON_HOVER,
                        (false, false) => BUTTON,
                    };
                    let ink = if main { CORAL_INK } else { TEXT_LIGHT };
                    rounded_rect(a.x, a.y, a.w, a.h, 10.0 * u, colour);
                    if w.note.is_empty() {
                        ui.title(&w.text, a.centre().x, mid, 23.0 * u, ink);
                    } else {
                        ui.title(&w.text, a.centre().x, a.y + 21.0 * u, 23.0 * u, ink);
                        ui.text_fit(&w.note, &Area { y: a.y + 34.0 * u, h: 22.0 * u, ..*a }, 13.5 * u, ink);
                    }
                }
                Look::Slider(level) => {
                    let track_w = a.w - SLIDER_VALUE_W * u;
                    rounded_rect(a.x, mid - 3.0 * u, track_w, 6.0 * u, 3.0 * u, SLOT);
                    rounded_rect(a.x, mid - 3.0 * u, track_w * level, 6.0 * u, 3.0 * u, BUTTON_ON);
                    disc(a.x + track_w * level, mid, 9.0 * u, TEXT_LIGHT);
                    ui.text_right(&w.text, a.x + a.w, mid, size, TEXT_LIGHT);
                }
            }
            if self.focus == Some(i) {
                ring(&a.grown(3.0 * u), 9.0 * u, 2.5 * u, HIGHLIGHT);
            }
        }
    }

    // ----- Mouse -------------------------------------------------------------------

    pub fn panel_press(&mut self, ui: &Ui, m: Vec2) {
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
        let (_, widgets) = self.widgets(ui);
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
            Action::Rumble(on) => {
                s.rumble = on;
                if on {
                    self.pads.rumble(0.6, 250);
                }
            }
            Action::Repeat(r) => s.repeat = r,
            Action::Large(on) => s.large_text = on,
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
