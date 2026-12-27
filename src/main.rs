//! MoBe Keel: load a ship with falling crates without tipping her over. The rules live in
//! the library (src/engine.rs); this program draws the ship, plays the sounds and turns
//! keys and controllers into moves.
//!
//! Keys: Left and Right move, Up or X turn, Z turn back, Down lower, Space let go,
//! C overboard, P or Esc pause, M music, F1 how to play, F11 full screen, F12 picture.
//!
//! The same program is the Android app (the folder android), played with the fingers.

// In release builds on Windows, don't open a console window next to the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "android")]
mod android;
mod art;
mod audio;
mod cat;
mod guide;
mod icon;
mod input;
#[cfg_attr(target_os = "android", path = "pads_android.rs")]
mod pads;
mod panels;
mod picture;
mod play;
mod ports;
mod scene;
mod settings;
mod sound;
mod touch;
mod ui;
mod update;

use audio::{Sounds, Studio};
use guide::Guide;
use input::{keyboard_menu, keys, Menu};
use macroquad::prelude::*;
use mobe_keel::engine::{Game, Mode, Over};
use pads::Pads;
use picture::{Column, View};
use play::{Act, Event, Play};
use scene::Quality;
use settings::{Detail, Settings, Stats};
use sound::Sfx;
use std::cell::Cell;
use std::rc::Rc;
use touch::{Fingers, Reach, Wish};
use ui::*;
use update::Updater;

/// Seconds a message stays.
const NOTE_TIME: f32 = 5.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Panel {
    None,
    Menu,
    Pause,
    Over,
    Settings,
    Stats,
    Guide,
}

#[derive(Clone, Copy, PartialEq)]
enum Button {
    New,
    Pause,
    Stats,
    Settings,
    Music,
    Sound,
    Motion,
    Help,
}

const BUTTONS: [(Button, &str); 8] = [
    (Button::New, "New ship"),
    (Button::Pause, "Pause"),
    (Button::Stats, "Stats"),
    (Button::Settings, ""),
    (Button::Music, ""),
    (Button::Sound, ""),
    (Button::Motion, ""),
    (Button::Help, "?"),
];

/// On a touch screen: the rest is in the menus.
const TOUCH_BUTTONS: [(Button, &str); 5] =
    [(Button::New, "Menu"), (Button::Pause, "Pause"), (Button::Settings, ""), (Button::Music, ""), (Button::Sound, "")];

const KEY_HELP: [(&str, &str); 7] = [
    ("Move", "← →"),
    ("Turn", "↑"),
    ("Turn back", "Z"),
    ("Lower", "↓"),
    ("Let go", "Space"),
    ("Overboard", "C"),
    ("Pause", "P"),
];

const PAD_HELP: [(&str, &str); 7] = [
    ("Move", "← →"),
    ("Turn", "A"),
    ("Turn back", "B"),
    ("Lower", "↓"),
    ("Let go", "Y or ↑"),
    ("Overboard", "X"),
    ("Pause", "Start"),
];

/// Watches how fast the picture is drawn.
#[derive(Default)]
pub struct Slow {
    frames: u32,
    seconds: f32,
    /// Long waits in a row.
    waits: u32,
    /// How often the picture has been too much for this computer: the first time the sky
    /// gets coarser, and the second time everything gets simpler.
    steps: u8,
}

impl Slow {
    pub fn new() -> Slow {
        // The pixels of a phone are so small that a coarser sky looks the same.
        Slow { steps: touch::on() as u8, ..Default::default() }
    }

    /// One more frame. True when it's now clear that this computer is too slow.
    fn frame(&mut self, dt: f32) -> bool {
        // A single long wait, as when the window is moved, says nothing. Many in a row do.
        self.waits = if dt > 0.25 { self.waits + 1 } else { 0 };
        if self.steps >= 2 || (1..5).contains(&self.waits) {
            return false;
        }
        self.frames += 1;
        self.seconds += dt;
        if self.seconds < 3.0 {
            return false;
        }
        let slow = self.frames < 90; // 30 a second
        self.steps += slow as u8;
        (self.frames, self.seconds) = (0, 0.0);
        slow
    }
}

pub struct App {
    settings: Settings,
    stats: Stats,
    play: Play,
    panel: Panel,
    /// The panel to go back to from Settings, Statistics or How to play.
    under: Panel,
    /// When the panel was opened.
    opened: f64,
    /// The widget chosen with the arrow keys or a controller.
    focus: Option<usize>,
    slider: Option<panels::Action>,
    pads: Pads,
    fingers: Fingers,
    /// The app is being used. The game pauses when it isn't.
    front: bool,
    /// The last thing pressed was on a controller.
    pad_used: bool,
    guide: Guide,
    note: String,
    note_age: f32,
    slow: Slow,
    sounds: Vec<Sfx>,
    /// Start the music from the beginning.
    music_again: bool,
    new_best: bool,
    /// F12 was pressed: take a picture of the ship in this frame.
    photo: bool,
    /// The panel came up over the ship, not from another panel.
    fresh: bool,
    stats_sea: Mode,
    confirm_reset: bool,
    mouse: Vec2,
    seed: Option<i32>,
    /// None if the game can't tell where its own file is.
    updater: Option<Updater>,
    /// Start the game again once it has closed.
    again: Rc<Cell<bool>>,
}

impl App {
    fn new(title: Font, updater: Option<Updater>, again: Rc<Cell<bool>>) -> App {
        let (settings, stats) = settings::load();
        let mut app = App {
            settings,
            stats,
            play: Play::idle(),
            panel: Panel::Menu,
            under: Panel::Menu,
            opened: 0.0,
            focus: None,
            slider: None,
            pads: Pads::new(),
            fingers: Fingers::default(),
            front: true,
            pad_used: false,
            guide: Guide::new(title),
            note: String::new(),
            note_age: 0.0,
            slow: Slow::new(),
            sounds: Vec::new(),
            music_again: false,
            new_best: false,
            fresh: false,
            photo: false,
            stats_sea: Mode::Calm,
            confirm_reset: false,
            mouse: touch::pointer(),
            seed: seed_option(),
            updater,
            again,
        };
        if let Some(updater) = &app.updater {
            updater.clean_up();
            // Not while the game is being worked on, unless there's a stand-in for GitHub.
            if app.settings.updates && (cfg!(not(debug_assertions)) || std::env::var_os("KEEL_UPDATES").is_some()) {
                updater.start();
            }
        }
        if let Some((game, seconds)) = settings::load_game() {
            app.play = Play::new(game);
            app.play.seconds = seconds;
        }
        app
    }

    fn sfx(&mut self, s: Sfx) {
        self.sounds.push(s);
    }

    fn say(&mut self, text: impl Into<String>) {
        (self.note, self.note_age) = (text.into(), 0.0);
    }

    fn save_settings(&self) {
        settings::save(&self.settings, &self.stats);
    }

    /// A ship is being loaded, whether or not it's paused.
    fn in_progress(&self) -> bool {
        !self.play.idle && self.play.game.over.is_none()
    }

    fn save_ship(&self) {
        if self.in_progress() {
            // Rows being stowed are already counted, so this is a fair moment at any time.
            settings::save_game(&self.play.game, self.play.seconds);
        }
    }

    // ----- Starting, pausing, ending ---------------------------------------------------

    fn begin(&mut self, mode: Mode, game: Option<Game>) {
        if self.in_progress() && self.play.game.crates > 0 {
            // Given up, but what was loaded counts.
            self.stats.sea_mut(self.play.game.mode).count(&self.play.game, self.play.seconds);
            self.save_settings();
        }
        let seed = self.seed.take().unwrap_or_else(time_seed);
        self.play = Play::new(game.unwrap_or_else(|| Game::new(mode, self.settings.shapes, seed)));
        self.panel = Panel::None;
        self.music_again = true;
        self.stats_sea = mode;
        self.save_ship();
        self.say(match mode {
            Mode::Calm => "Calm harbour. Keep the load level.",
            Mode::Storm => "Storm sea. Load her between the waves.",
        });
        if self.hint().is_some() {
            self.note.clear(); // the first hint says more
        }
    }

    fn resume(&mut self) {
        self.panel = Panel::None;
    }

    fn open(&mut self, panel: Panel) {
        if matches!(panel, Panel::Settings | Panel::Stats | Panel::Guide) {
            // Come back to a panel, never straight into a moving game.
            self.under = match self.panel {
                Panel::None if self.in_progress() => Panel::Pause,
                Panel::None => Panel::Over,
                Panel::Settings | Panel::Stats | Panel::Guide => self.under,
                base => base,
            };
        }
        if panel == Panel::Menu && self.play.game.over.is_some() {
            self.play = Play::idle();
        }
        if panel == Panel::Guide {
            self.guide.open();
            self.guide.paint = self.settings.paint;
        }
        if panel == Panel::Stats && !self.play.idle {
            self.stats_sea = self.play.game.mode;
        }
        self.play.let_go_of_everything();
        self.save_ship();
        self.fresh = self.panel == Panel::None;
        self.panel = panel;
        self.opened = get_time();
        self.focus = None;
        self.slider = None;
        self.confirm_reset = false;
    }

    /// Esc, or B on a controller.
    fn back(&mut self) {
        match self.panel {
            Panel::Settings | Panel::Stats | Panel::Guide => self.open(self.under),
            Panel::Pause => self.resume(),
            Panel::Menu if self.in_progress() => self.resume(),
            Panel::Over => self.open(Panel::Menu),
            _ => {}
        }
    }

    fn pause(&mut self) {
        if self.panel == Panel::None && self.in_progress() {
            self.open(Panel::Pause);
        } else if self.panel == Panel::Pause {
            self.resume();
        }
    }

    fn finished(&mut self) {
        let g = &self.play.game;
        self.new_best = self.stats.sea_mut(g.mode).count(g, self.play.seconds);
        settings::clear_game();
        self.save_settings();
    }

    fn fullscreen(&mut self, on: bool) {
        self.settings.fullscreen = on;
        set_fullscreen(on);
    }

    /// What Android has to know: whether Back does something in the game (otherwise it puts
    /// the app aside), and whether to draw fewer pixels.
    #[cfg(target_os = "android")]
    fn tell_phone(&self, coarse: &mut bool) {
        android::set_can_go_back(!matches!(self.panel, Panel::Menu | Panel::Pause));
        let light = self.quality() == Quality::Simple;
        if *coarse != light {
            *coarse = light;
            android::draw_coarsely(light);
        }
    }

    fn quit(&mut self) {
        self.save_ship();
        self.save_settings();
        macroquad::miniquad::window::quit();
    }

    // ----- Every frame ---------------------------------------------------------------

    fn update(&mut self, ui: &Ui, view: &View) {
        self.pads.poll();
        self.note_age += get_frame_time();
        let m: Vec2 = mouse_position().into();
        if m.distance(self.mouse) > 2.0 {
            self.mouse = m;
            self.focus = None; // back to the mouse
        }
        if self.pads.touched() {
            self.pad_used = true;
        } else if get_last_key_pressed().is_some() {
            self.pad_used = false;
        }
        self.front = window_in_front();
        if !self.front && self.panel == Panel::None && self.in_progress() {
            self.open(Panel::Pause);
        }
        self.photo = is_key_pressed(KeyCode::F12) && self.panel != Panel::Guide;
        if is_key_pressed(KeyCode::F11) {
            self.fullscreen(!self.settings.fullscreen);
            self.save_settings();
        }
        if is_key_pressed(KeyCode::M) {
            self.press(Button::Music);
        }
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let playing = self.panel == Panel::None && self.in_progress();
        self.touch_input(view, playing);
        if clicked && m.y < ui.header_h {
            let near = if touch::on() { 6.0 * ui.u } else { 0.0 };
            if let Some((button, _)) = buttons(ui).into_iter().find(|(_, a)| a.grown(near / 2.0).contains(m)) {
                self.sfx(Sfx::Click);
                self.press(button);
            }
        } else if is_key_pressed(KeyCode::F1) {
            self.press(Button::Help);
        } else if self.panel == Panel::Guide {
            let menu = both(keyboard_menu(), self.pads.menu());
            if self.guide.update(ui, m, self.pads.scroll()) || menu.back || self.pads.start() {
                self.back();
            }
        } else if self.panel != Panel::None {
            self.panel_input(ui, m, clicked);
        } else {
            self.play_input(view, m, clicked);
        }

        // Time stands still while a panel covers a ship that's being loaded.
        if self.panel == Panel::None || !self.in_progress() {
            self.play.advance(get_frame_time(), self.settings.motion, self.settings.repeat);
        }
        let measuring = self.panel == Panel::None && self.settings.detail == Detail::Auto;
        if measuring && self.slow.frame(get_frame_time()) && self.slow.steps == 2 {
            self.say("The graphics are now lighter, to keep the game quick. Settings can change it back.");
        }
        self.play.beat(self.stats.sea(self.play.game.mode).best_score);
        while let Some(e) = self.play.events.pop_front() {
            match e {
                Event::Sound(s) => self.sfx(s),
                Event::Say(text) => self.say(text),
                #[cfg(target_os = "android")]
                Event::Rumble(strength, ms) if self.settings.rumble => shake_phone(strength, ms),
                Event::Rumble(strength, ms) if self.settings.rumble && self.pad_used => self.pads.rumble(strength, ms),
                Event::Rumble(..) => {}
                Event::Landed => {
                    self.save_ship();
                    self.fingers.landed();
                }
                Event::Over => self.finished(),
            }
        }
        let wait = if self.play.game.over == Some(Over::Capsized) { 3.8 } else { 1.0 };
        if self.panel == Panel::None && self.play.game.over.is_some() && self.play.over_for > wait {
            self.open(Panel::Over);
        }
    }

    fn panel_input(&mut self, ui: &Ui, m: Vec2, clicked: bool) {
        if clicked {
            return self.panel_press(ui, m);
        }
        if self.slider.is_some() {
            if is_mouse_button_down(MouseButton::Left) {
                return self.panel_drag(ui, m);
            }
            self.slider = None;
            self.save_settings();
        }
        let start = is_key_pressed(KeyCode::P) || self.pads.start();
        if start && matches!(self.panel, Panel::Pause | Panel::Menu) && self.in_progress() {
            return self.resume();
        }
        let mut menu = both(keyboard_menu(), self.pads.menu());
        if self.panel == Panel::Over {
            // Don't take the last press of a lost game as an answer.
            menu.confirm &= get_time() - self.opened > 0.7;
        }
        self.panel_menu(ui, menu);
    }

    /// Dragging, tapping and flicking the crate, and the buttons on the screen.
    fn touch_input(&mut self, view: &View, playing: bool) {
        if !touch::on() {
            return;
        }
        let reach = Reach {
            buttons: &view.buttons,
            field: view.field(),
            middle: view.middle(),
            square: view.square(),
            density: touch::density(),
            playing,
        };
        for wish in self.fingers.update(get_time(), &touch::touching(), &reach) {
            match wish {
                Wish::Press(act) => self.play.press(act, self.settings.repeat),
                Wish::Release(act) => self.play.release(act),
                // A drag brings a crate down onto the others, but doesn't fix it there.
                Wish::Once(Act::Down) if self.play.game.rest() <= self.play.game.now.y => {}
                Wish::Once(act) => self.play.act(act),
            }
        }
    }

    fn play_input(&mut self, view: &View, m: Vec2, clicked: bool) {
        if [KeyCode::P, KeyCode::Escape, KeyCode::Back].into_iter().any(is_key_pressed) || self.pads.start() {
            if self.in_progress() {
                return self.pause();
            }
            // Don't make anyone wait for the ship to finish sinking.
            return self.open(Panel::Over);
        }
        let repeat = self.settings.repeat;
        for act in Act::ALL {
            if keys(act).iter().any(|k| is_key_released(*k)) || self.pads.released(act) {
                self.play.release(act);
            }
            if keys(act).iter().any(|k| is_key_pressed(*k)) || self.pads.pressed(act) {
                self.play.press(act, repeat);
            }
        }
        if clicked && picture::throw_button(view).contains(m) {
            self.play.act(Act::Throw);
        }
    }

    fn press(&mut self, button: Button) {
        let toggle = |app: &mut App, panel: Panel| {
            if app.panel == panel {
                app.back();
            } else {
                app.open(panel);
            }
        };
        match button {
            Button::New => {
                if self.panel != Panel::Menu {
                    self.open(Panel::Menu);
                }
            }
            Button::Pause => self.pause(),
            Button::Stats => toggle(self, Panel::Stats),
            Button::Settings => toggle(self, Panel::Settings),
            Button::Help => toggle(self, Panel::Guide),
            Button::Music => self.settings.music = !self.settings.music,
            Button::Sound => self.settings.sound = !self.settings.sound,
            Button::Motion => {
                self.settings.motion = !self.settings.motion;
                self.say(if self.settings.motion { "Motion on." } else { "Motion off." });
            }
        }
        self.save_settings();
    }

    // ----- Drawing ---------------------------------------------------------------------

    fn quality(&self) -> Quality {
        match (self.settings.detail, self.slow.steps) {
            (Detail::Full, _) | (Detail::Auto, 0) => Quality::Full,
            (Detail::Auto, 1) => Quality::Half,
            _ => Quality::Simple,
        }
    }

    /// Draw the ship alone, without gauge or buttons, and save that as a picture.
    /// The normal frame is drawn over it before anyone sees it.
    fn take_photo(&mut self, ui: &Ui) {
        picture::draw_scene(
            &View::new(ui, true, self.settings.paint, false),
            &self.play,
            self.settings.motion,
            false,
            self.quality(),
        );
        unsafe { get_internal_gl() }.flush();
        let mut image = get_screen_data();
        // The rows come from the bottom up: leave out those behind the header.
        let rows = image.height().saturating_sub((ui.header_h * screen_dpi_scale()).ceil() as usize);
        image.bytes.truncate(image.width() * rows * 4);
        image.height = rows as u16;
        for a in image.bytes.iter_mut().skip(3).step_by(4) {
            *a = 255;
        }
        let saved = settings::pictures().and_then(|dir| {
            std::fs::create_dir_all(&dir).ok()?;
            let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
            let file = dir.join(format!("Port {} - {seconds}.png", self.play.game.port()));
            // Exporting stops the game if the file can't be made, so try that first.
            std::fs::write(&file, []).ok()?;
            image.export_png(file.to_str()?);
            Some(dir)
        });
        self.say(match saved {
            Some(dir) => format!("Picture saved in {}", dir.display()),
            None => "The picture could not be saved.".to_string(),
        });
    }

    fn draw(&self, ui: &Ui, view: &View) {
        let m = touch::pointer();
        clear_background(PANEL);
        if self.panel == Panel::Guide {
            let time = if self.settings.motion { get_time() as f32 } else { 0.0 };
            self.guide.draw(ui, m, time);
        } else {
            let quality = self.quality();
            picture::draw_scene(view, &self.play, self.settings.motion, self.settings.preview, quality);
            if !self.play.idle {
                picture::draw_cheers(ui, view, &self.play);
                picture::draw_gauge(ui, view, &self.play, self.settings.preview);
                let best = self.stats.sea(self.play.game.mode).best_score;
                let help: &[_] = if touch::on() {
                    &[]
                } else if self.pad_used && self.pads.is_connected() {
                    &PAD_HELP
                } else {
                    &KEY_HELP
                };
                picture::draw_column(ui, view, &self.play, Column { best, mouse: m, help });
                picture::draw_buttons(ui, view, |act| self.fingers.holds(act));
                self.draw_note(ui, view);
            }
            if self.panel != Panel::None {
                self.draw_panel(ui, m);
            }
        }
        self.draw_header(ui, m);
    }

    /// The last message, on the water.
    /// One thing to know at a time, all through the first ship.
    fn hint(&self) -> Option<String> {
        let play = &self.play;
        let g = &play.game;
        if play.idle || g.over.is_some() || Mode::ALL.iter().any(|m| self.stats.sea(*m).ships > 0) {
            return None;
        }
        let (pad, hand) = (self.pad_used, touch::on());
        let lean = g.lean();
        let text = match (g.crates, g.rows) {
            (0, _) if play.seconds < 7.0 && hand => {
                "Drag to move the crate. Tap right or left of the ship's middle to turn it that way."
            }
            (0, _) if hand => "Swipe down to let the crate go. The outline shows where it will land.",
            (0, _) if play.seconds < 7.0 && pad => "The stick moves the crate, and A turns it.",
            (0, _) if play.seconds < 7.0 => "Left and Right move the crate, and Up turns it.",
            (0, _) if pad => "Y lets the crate go. The outline shows where it will land.",
            (0, _) => "Space lets the crate go. The outline shows where it will land.",
            _ if lean.abs() > 0.65 => {
                let (to, from) = if lean > 0.0 { ("right", "left") } else { ("left", "right") };
                return Some(format!("She leans hard to the {to}. Put weight on the {from}."));
            }
            (1, _) => "She leans to her heavier side. Tea is light, timber heavier, iron heaviest.",
            (2..=3, 0) => "At the top, the needle is her lean now. The dashed box is her lean after this crate.",
            (_, 0) => "Fill a row from side to side to stow it.",
            (_, 1..=2) => "Stow a row with the needle in the green, and it counts double.",
            (_, 3..=4) if g.overboard > 0 && hand => "If a crate fits nowhere, throw it overboard.",
            (_, 3..=4) if g.overboard > 0 && pad => "If a crate fits nowhere, X throws it overboard.",
            (_, 3..=4) if g.overboard > 0 => "If a crate fits nowhere, C throws it overboard.",
            _ => return None,
        };
        Some(text.to_string())
    }

    fn draw_note(&self, ui: &Ui, view: &View) {
        let mut fade = (NOTE_TIME - self.note_age).clamp(0.0, 1.0);
        let mut note = self.note.clone();
        if fade <= 0.0 || note.is_empty() {
            // Nothing new to tell, so there's room for a hint.
            let Some(hint) = self.hint().filter(|_| self.panel == Panel::None) else { return };
            fade = if note.is_empty() { 1.0 } else { ((self.note_age - NOTE_TIME) * 3.0).clamp(0.0, 1.0) };
            note = hint;
        }
        let u = ui.u;
        // On a phone it takes the lines it needs, rather than small letters.
        let (lines, size) = if view.tall {
            (ui.wrap(&note, view.ship.w - 46.0 * u, 15.0 * u), 15.0 * u)
        } else {
            let size = ui.size_to_fit(&note, view.ship.w - 60.0 * u, 16.0 * u);
            (vec![note], size)
        };
        let w = lines.iter().map(|l| ui.text_size(l, size).width).fold(0.0, f32::max) + 30.0 * u;
        let c = view.ship.centre().x;
        let line = 20.0 * u;
        let h = 12.0 * u + line * lines.len() as f32;
        let y = view.note_at(h) - h / 2.0;
        let a = Area { x: c - w / 2.0, y, w, h };
        gradient_rect(
            &a.grown(1.5 * u),
            17.5 * u,
            with_alpha(BRASS, 0.7 * fade),
            with_alpha(darker(BRASS, 0.5), 0.7 * fade),
        );
        gradient_rect(&a, 16.0 * u, with_alpha(darker(INK, 1.4), fade), with_alpha(INK, fade));
        for (i, text) in lines.iter().enumerate() {
            let y = y + 6.0 * u + line * (i as f32 + 0.5);
            ui.text_centered(text, c, y, size, with_alpha(TEXT_LIGHT, fade));
        }
    }

    fn draw_header(&self, ui: &Ui, m: Vec2) {
        let u = ui.u;
        let bar = Area { x: 0.0, y: 0.0, w: screen_width(), h: ui.header_h };
        let shade = Area { y: bar.h, h: 7.0 * u, ..bar };
        gradient_rect(&shade, 0.0, with_alpha(BLACK, 0.35), with_alpha(BLACK, 0.0));
        gradient_rect(&bar, 0.0, darker(HEADER, 1.35), darker(HEADER, 0.80));
        let rim = Area { y: bar.h - 2.0 * u, h: 2.0 * u, ..bar };
        gradient_rect(&rim, 0.0, BRASS, darker(BRASS, 0.55));
        let mut end = 0.0;
        for (&(button, label), (_, a)) in header_buttons().iter().zip(buttons(ui)) {
            let active = match button {
                Button::New => self.panel == Panel::Menu,
                Button::Pause => self.panel == Panel::Pause,
                Button::Stats => self.panel == Panel::Stats,
                Button::Settings => self.panel == Panel::Settings,
                Button::Help => self.panel == Panel::Guide,
                _ => false,
            };
            let color = match (active, a.contains(m)) {
                (true, _) => BUTTON_ON,
                (false, true) => BUTTON_HOVER,
                (false, false) => BUTTON,
            };
            key(&a, 7.0 * u, u, color);
            match button {
                Button::Settings => draw_gear(&a, u, color),
                Button::Music => draw_music_note(&a, self.settings.music, u),
                Button::Sound => draw_speaker(&a, self.settings.sound, u),
                Button::Motion => draw_wave(&a, self.settings.motion, u),
                _ => ui.text_fit(label, &a, BUTTON_LABEL_SIZE * u, TEXT_LIGHT),
            }
            end = a.x + a.w;
        }
        // On the right: which sea, and how far along.
        let text = if self.play.idle {
            "MoBe Keel".to_string()
        } else {
            format!("{}, port {}", self.play.game.mode.name(), self.play.game.port())
        };
        let room = screen_width() - end - 30.0 * u;
        if room < 90.0 * u {
            return; // a narrow phone
        }
        let size = ui.size_to_fit(&text, room, BUTTON_LABEL_SIZE * u);
        ui.text_right(&text, screen_width() - 15.0 * u, ui.header_h / 2.0, size, TEXT_SOFT);
    }
}

fn both(a: Menu, b: Menu) -> Menu {
    Menu {
        up: a.up || b.up,
        down: a.down || b.down,
        left: a.left || b.left,
        right: a.right || b.right,
        confirm: a.confirm || b.confirm,
        back: a.back || b.back,
    }
}

fn header_buttons() -> &'static [(Button, &'static str)] {
    if touch::on() {
        &TOUCH_BUTTONS
    } else {
        &BUTTONS
    }
}

/// Where the buttons in the header are.
fn buttons(ui: &Ui) -> Vec<(Button, Area)> {
    let u = ui.u;
    let mut x = 10.0 * u;
    let mut out = Vec::new();
    let (top, square) = if touch::on() { (5.0 * u, 43.0 * u) } else { (8.0 * u, 36.0 * u) };
    for &(button, label) in header_buttons() {
        let icon = label.len() < 2;
        let w = if icon { square } else { ui.text_size(label, BUTTON_LABEL_SIZE * u).width + 22.0 * u };
        out.push((button, Area { x, y: top, w, h: ui.header_h - 2.0 * top }));
        x += w + 6.0 * u;
    }
    out
}

// ----- The window ------------------------------------------------------------------

/// Samples for each pixel, for smooth edges.
fn samples() -> i32 {
    #[cfg(target_os = "android")]
    return android::samples();
    #[cfg(not(target_os = "android"))]
    4
}

fn window_conf() -> Conf {
    let (width, height) = start_size();
    Conf {
        window_title: "MoBe Keel".to_owned(),
        window_width: width,
        window_height: height,
        window_resizable: true,
        high_dpi: true, // draw at full resolution on scaled (125%, 150%...) displays
        sample_count: samples(),
        icon: Some(make_icon()),
        // On Android, a frame is only drawn when it's asked for (`frame`, below), so that
        // the game rests while the app is put aside.
        platform: macroquad::miniquad::conf::Platform {
            blocking_event_loop: cfg!(target_os = "android"),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// The window size to start with: 1100 x 820, or smaller so it fits on the screen.
/// (A 1366 x 768 laptop at 125% scaling only has room for about 1050 x 540.)
/// The window can always be resized or maximized afterwards.
fn start_size() -> (i32, i32) {
    let (mut w, mut h) = (1100, 820);
    if let Some((free_w, free_h)) = screen_work_area() {
        // Leave room for the window's title bar and borders.
        w = w.min(free_w - 40);
        h = h.min(free_h - 70);
    }
    (w.max(640), h.max(460))
}

/// The part of the screen not covered by the taskbar, in Windows' scaled units
/// (the same units as the window size above).
#[cfg(windows)]
fn screen_work_area() -> Option<(i32, i32)> {
    use std::ffi::c_void;
    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, data: *mut c_void, win_ini: u32) -> i32;
        fn GetDC(window: *mut c_void) -> *mut c_void;
        fn ReleaseDC(window: *mut c_void, dc: *mut c_void) -> i32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn GetDeviceCaps(dc: *mut c_void, index: i32) -> i32;
    }
    const SPI_GETWORKAREA: u32 = 0x0030;
    const LOGPIXELSX: i32 = 88;
    // SAFETY: plain Win32 queries that only fill in the structures given to them.
    unsafe {
        let mut area = Rect { left: 0, top: 0, right: 0, bottom: 0 };
        if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut Rect as *mut c_void, 0) == 0 {
            return None;
        }
        // If Windows reports real pixels, convert them to scaled units.
        let screen = GetDC(std::ptr::null_mut());
        let dpi = if screen.is_null() {
            96
        } else {
            let dpi = GetDeviceCaps(screen, LOGPIXELSX);
            ReleaseDC(std::ptr::null_mut(), screen);
            dpi
        };
        let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
        let w = ((area.right - area.left) as f32 / scale) as i32;
        let h = ((area.bottom - area.top) as f32 / scale) as i32;
        (w > 0 && h > 0).then_some((w, h))
    }
}

#[cfg(not(windows))]
fn screen_work_area() -> Option<(i32, i32)> {
    None
}

fn make_icon() -> macroquad::miniquad::conf::Icon {
    macroquad::miniquad::conf::Icon {
        small: icon::icon_pixels(16).try_into().expect("16x16 icon"),
        medium: icon::icon_pixels(32).try_into().expect("32x32 icon"),
        big: icon::icon_pixels(64).try_into().expect("64x64 icon"),
    }
}

/// Is this the window being used? The game pauses when it isn't.
#[cfg(windows)]
fn window_in_front() -> bool {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> *mut c_void;
        fn GetWindowThreadProcessId(window: *mut c_void, process: *mut u32) -> u32;
    }
    let mut process = 0;
    // SAFETY: plain Win32 queries; the second only fills in the number it is given, and
    // accepts a window that has just been closed.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
    process == std::process::id()
}

#[cfg(target_os = "android")]
fn window_in_front() -> bool {
    android::in_front()
}

#[cfg(not(any(windows, target_os = "android")))]
fn window_in_front() -> bool {
    true
}

/// A phone is lighter than a controller, and lies in the hand: shorter is enough.
#[cfg(target_os = "android")]
fn shake_phone(strength: f32, ms: u32) {
    android::vibrate((strength.clamp(0.05, 1.0) * 255.0) as i32, (ms as f32 * 0.35).clamp(12.0, 250.0) as i32);
}

/// Wait for the next frame. Android has to be asked for one, unless the app is put aside.
async fn frame(front: bool) {
    if cfg!(target_os = "android") && front {
        macroquad::miniquad::window::schedule_update();
    }
    next_frame().await
}

/// A new game's number, from the clock.
fn time_seed() -> i32 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(42, |d| (d.as_nanos() / 1000) as i32)
}

/// `--seed 2026`: load the same crates as another game with that number.
fn seed_option() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    let at = args.iter().position(|a| a == "--seed")?;
    args.get(at + 1)?.parse().ok()
}

fn main() {
    #[cfg(all(debug_assertions, not(target_os = "android")))]
    touch::pretend();
    // Before an update can give the program's file another name.
    let program = std::env::current_exe().ok();
    let again = Rc::new(Cell::new(false));
    let updater = program.clone().map(Updater::new);
    macroquad::Window::from_config(window_conf(), play(updater, again.clone()));
    update::finish(program.as_deref(), again.get());
}

async fn play(updater: Option<Updater>, again: Rc<Cell<bool>>) {
    let font = |bytes: &[u8]| load_ttf_font_from_bytes(bytes).expect("the bundled fonts should load");
    let plain = font(include_bytes!("../assets/NunitoSans-ExtraBold.ttf"));
    let signs = font(include_bytes!("../assets/DejaVuSans-Bold.ttf"));
    let title = font(include_bytes!("../assets/LilitaOne-Regular.ttf"));
    let mut app = App::new(title.clone(), updater, again);
    if app.settings.fullscreen {
        set_fullscreen(true);
    }
    // Something to look at while the sounds and music are made (a moment, once).
    for _ in 0..2 {
        let ui = Ui::new(&plain, &signs, &title, false);
        clear_background(PANEL);
        ui.title("MoBe Keel", screen_width() / 2.0, screen_height() / 2.0, 46.0 * ui.u, HIGHLIGHT);
        frame(true).await;
    }
    let studio = Studio::open();
    art::art();
    let mut sounds = Sounds::load(studio).await;
    #[cfg(target_os = "android")]
    let mut coarse = false;
    loop {
        let ui = Ui::new(&plain, &signs, &title, app.settings.large_text);
        app.update(&ui, &View::new(&ui, app.play.idle, app.settings.paint, app.settings.buttons));
        // The text size may have changed: draw with fresh sizes.
        let ui = Ui::new(&plain, &signs, &title, app.settings.large_text);
        if std::mem::take(&mut app.photo) {
            app.take_photo(&ui);
        }
        app.draw(&ui, &View::new(&ui, app.play.idle, app.settings.paint, app.settings.buttons));
        #[cfg(target_os = "android")]
        app.tell_phone(&mut coarse);
        let volume = if app.settings.sound { app.settings.sound_volume } else { 0.0 };
        for s in std::mem::take(&mut app.sounds) {
            sounds.play(s, volume);
        }
        let music = app.settings.music && app.panel == Panel::None && app.in_progress();
        sounds.update_music(music, app.settings.music_volume, std::mem::take(&mut app.music_again));
        let at_sea = app.settings.sound && app.panel == Panel::None && app.in_progress();
        sounds.update_sea(at_sea, app.play.game.mode == Mode::Storm, app.settings.sound_volume);
        frame(app.front).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_slow_computer_is_found_slow() {
        let run = |dt: f32| {
            (0..2000).any({
                let mut s = Slow::default();
                move |_| s.frame(dt)
            })
        };
        assert!(!run(1.0 / 60.0) && !run(1.0 / 40.0) && run(1.0 / 15.0) && run(0.5));
    }

    #[test]
    fn icon_sizes_are_right() {
        let _ = make_icon(); // would panic if a size were wrong
        let ico = icon::ico_file(&[16, 32, 48, 256]);
        assert_eq!(&ico[0..4], &[0, 0, 1, 0]);
        assert_eq!(u16::from_le_bytes([ico[4], ico[5]]), 4);
    }
}
