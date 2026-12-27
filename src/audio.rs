//! Playing the sounds made in src/sound.rs, and fading the music in and out.

use crate::sound::{self, Sfx};
use macroquad::audio::*;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::thread::JoinHandle;

/// How loud the music is at 100%, compared with the effects.
const MUSIC_LEVEL: f32 = 0.5;
/// Seconds the music takes to fade in or out.
const FADE: f32 = 0.7;

/// How loud the water is at 100%, compared with the effects.
const SEA_LEVEL: f32 = 0.22;

/// A sound that goes on and on, and fades in and out.
struct Loop {
    sound: Sound,
    playing: bool,
    fade: f32,       // 0 to 1
    set_volume: f32, // what the player was last told
}

impl Loop {
    async fn load(file: Making) -> Option<Loop> {
        let sound = load_sound_from_bytes(&file.join().ok()?).await.ok()?;
        Some(Loop { sound, playing: false, fade: 0.0, set_volume: -1.0 })
    }

    /// Fade towards on or off. Call once per frame.
    fn update(&mut self, on: bool, volume: f32) {
        let on = on && volume > 0.0;
        let step = get_frame_time().min(0.05) / FADE;
        self.fade = (self.fade + if on { step } else { -step }).clamp(0.0, 1.0);
        let level = self.fade * self.fade * volume;
        if on && !self.playing {
            play_sound(&self.sound, PlaySoundParams { looped: true, volume: level });
            self.playing = true;
        } else if self.playing && level != self.set_volume {
            set_sound_volume(&self.sound, level);
        }
        self.set_volume = level;
    }
}

/// A sound file that another thread is making.
type Making = JoinHandle<Vec<u8>>;

fn make(render: impl FnOnce() -> Vec<f32> + Send + 'static) -> Making {
    std::thread::spawn(|| sound::wav(&render()))
}

/// Every sound, being made while the pictures are: phones take a while over both.
pub struct Studio {
    effects: JoinHandle<Vec<(Sfx, Vec<u8>)>>,
    music: Making,
    sea: Making,
    storm: Making,
}

impl Studio {
    pub fn open() -> Studio {
        Studio {
            effects: std::thread::spawn(|| {
                Sfx::all().into_iter().map(|sfx| (sfx, sound::wav(&sound::render(sfx)))).collect()
            }),
            music: make(sound::render_music),
            sea: make(|| sound::render_sea(false)),
            storm: make(|| sound::render_sea(true)),
        }
    }
}

pub struct Sounds {
    loaded: HashMap<Sfx, Sound>,
    last_played: HashMap<Sfx, f64>,
    music: Option<Loop>,
    sea: Option<Loop>,
    storm: Option<Loop>,
}

impl Sounds {
    /// Load every sound. If one can't be loaded, the game runs without it.
    pub async fn load(studio: Studio) -> Sounds {
        let mut loaded = HashMap::new();
        for (sfx, file) in studio.effects.join().unwrap_or_default() {
            if let Ok(s) = load_sound_from_bytes(&file).await {
                loaded.insert(sfx, s);
            }
        }
        Sounds {
            loaded,
            last_played: HashMap::new(),
            music: Loop::load(studio.music).await,
            sea: Loop::load(studio.sea).await,
            storm: Loop::load(studio.storm).await,
        }
    }

    pub fn play(&mut self, sfx: Sfx, volume: f32) {
        let now = get_time();
        // Don't stack copies of the same sound.
        if volume <= 0.0 || self.last_played.get(&sfx).is_some_and(|&t| now - t < 0.025) {
            return;
        }
        self.last_played.insert(sfx, now);
        if let Some(s) = self.loaded.get(&sfx) {
            play_sound(s, PlaySoundParams { looped: false, volume });
        }
    }

    /// Fade the music towards on or off. Call once per frame. `again` starts it from the
    /// beginning, for a new ship.
    pub fn update_music(&mut self, on: bool, volume: f32, again: bool) {
        let Some(music) = &mut self.music else { return };
        if again && music.playing && music.fade < 0.3 {
            stop_sound(&music.sound);
            music.playing = false;
        }
        music.update(on, volume * MUSIC_LEVEL);
    }

    /// The water, and rain in a storm. Call once per frame.
    pub fn update_sea(&mut self, on: bool, storm: bool, volume: f32) {
        for (sea, wanted) in [(&mut self.sea, !storm), (&mut self.storm, storm)] {
            if let Some(sea) = sea {
                sea.update(on && wanted, volume * SEA_LEVEL);
            }
        }
    }
}
