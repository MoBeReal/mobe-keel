//! Playing the sounds made in src/sound.rs, and fading the music in and out.

use crate::sound::{self, Sfx};
use macroquad::audio::*;
use macroquad::prelude::*;
use std::collections::HashMap;

/// How loud the music is at 100%, compared with the effects.
const MUSIC_LEVEL: f32 = 0.5;
/// Seconds the music takes to fade in or out.
const FADE: f32 = 0.7;

pub struct Sounds {
    loaded: HashMap<Sfx, Sound>,
    last_played: HashMap<Sfx, f64>,
    music: Option<Sound>,
    playing: bool,
    fade: f32,       // 0 to 1
    set_volume: f32, // what the player was last told
}

impl Sounds {
    /// Make every sound. If one can't be loaded, the game runs without it.
    pub async fn load() -> Sounds {
        let mut loaded = HashMap::new();
        for sfx in Sfx::all() {
            if let Ok(s) = load_sound_from_bytes(&sound::wav(&sound::render(sfx))).await {
                loaded.insert(sfx, s);
            }
        }
        let music = load_sound_from_bytes(&sound::wav(&sound::render_music())).await.ok();
        Sounds { loaded, last_played: HashMap::new(), music, playing: false, fade: 0.0, set_volume: -1.0 }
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
        let Some(music) = &self.music else { return };
        if again && self.playing && self.fade < 0.3 {
            stop_sound(music);
            self.playing = false;
        }
        let on = on && volume > 0.0;
        let step = get_frame_time().min(0.05) / FADE;
        self.fade = (self.fade + if on { step } else { -step }).clamp(0.0, 1.0);
        let level = self.fade * self.fade * volume * MUSIC_LEVEL;
        if on && !self.playing {
            play_sound(music, PlaySoundParams { looped: true, volume: level });
            self.playing = true;
        } else if self.playing && level != self.set_volume {
            set_sound_volume(music, level);
        }
        self.set_volume = level;
    }
}
