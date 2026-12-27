//! Updating on Android. The app's Java part (android/java/MainActivity.java) does the
//! downloading and hands the new version to Android, which asks the player and only accepts
//! an app signed with the same key. Nothing is downloaded before the player asks for it.

use super::{numbers, read_app, App, State};
use crate::android;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// About the app in the latest release. (GitHub's own service for this question refuses to
/// answer when too many people behind one address ask, as phones are.)
const LATEST: &str = "https://github.com/MoBeReal/mobe-keel/releases/latest/download/android.txt";
/// Updates come from here and nowhere else.
const DOWNLOADS: &str = "https://github.com/MoBeReal/mobe-keel/releases/download";

struct Now {
    state: State,
    found: Option<App>,
}

/// Changed by the game, and by the app from threads of its own.
static NOW: Mutex<Now> = Mutex::new(Now { state: State::Idle, found: None });

fn now() -> MutexGuard<'static, Now> {
    NOW.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Updater;

impl Updater {
    pub fn new(_program: PathBuf) -> Self {
        Updater
    }

    pub fn state(&self) -> State {
        now().state.clone()
    }

    /// Looks for a newer version, in the background.
    pub fn start(&self) {
        {
            let mut now = now();
            if matches!(now.state, State::Checking | State::Downloading(_) | State::Asking(_)) {
                return;
            }
            now.state = State::Checking;
        }
        android::check_for_update(LATEST);
    }

    /// Downloads the version that was found, and has Android ask the player to install it.
    /// (That question can be left without an answer, so it can be asked again.)
    pub fn install(&self) {
        let app = {
            let mut now = now();
            if matches!(now.state, State::Checking | State::Downloading(_)) {
                return;
            }
            let Some(app) = now.found.clone() else { return };
            now.state = State::Downloading(app.version.clone());
            app
        };
        let v = &app.version;
        android::install_update(&format!("{DOWNLOADS}/v{v}/MoBeKeel-v{v}-android.apk"), app.size, &app.checksum);
    }

    /// Nothing is left behind here.
    pub fn clean_up(&self) {}
}

/// What android.txt says. Nothing if it couldn't be reached.
pub fn checked(answer: Option<String>) {
    let mut now = now();
    now.found = None;
    now.state = match answer.map(|text| read_app(&text)) {
        None => State::Failed("GitHub can't be reached. Are you online?".into()),
        // Empty: there is no such file. Otherwise a hotel's sign-in page, say.
        Some(None) => State::Failed("No published version for Android was found.".into()),
        Some(Some(app)) if numbers(&app.version) > numbers(mobe_keel::VERSION) => {
            let version = app.version.clone();
            now.found = Some(app);
            State::Available(version)
        }
        Some(Some(_)) => State::Newest,
    };
}

/// How the installing goes: the numbers are the ones in MainActivity.java.
pub fn status(code: i32) {
    let mut now = now();
    let version = now.found.as_ref().map(|a| a.version.clone()).unwrap_or_default();
    now.state = match code {
        0 => State::Asking(version),
        1 => State::Available(version), // the player said no
        2 => State::Failed("The download didn't work. Please try again.".into()),
        3 => State::Failed("The new version was damaged on the way, so it wasn't installed.".into()),
        _ => State::Failed("Android couldn't install the new version.".into()),
    };
}

/// Android closes the game to update it, so there's nothing to finish.
pub fn finish(_program: Option<&Path>, _again: bool) {}
