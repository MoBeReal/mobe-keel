# Developing MoBe Keel

Written in Rust with [macroquad](https://macroquad.rs).

- `cargo run --release -- --seed 2026` starts the first ship with a given series of crates.
- `cargo test --release` runs the tests.
- Set `KEEL_DIR` to keep saved games in another folder while trying things out.
- On Linux, install the ALSA and udev development packages first (`libasound2-dev` and `libudev-dev` on Ubuntu).

## Android

`android/build.sh` builds the app, and its first lines say what it needs. To see the phone's screens on a computer, run `cargo run` with `KEEL_TOUCH=2` and make the window high and narrow: the mouse is your finger.

## Signing

Android only installs an update signed with the same key as the installed app. Releases are signed with the repository secret `ANDROID_KEY`: the password, a colon, and the key file as Base64. Never commit the key, and keep a backup.

## Code

- `src/engine.rs`: the rules and saved games.
- `src/players.rs`: simulated players, for testing the rules.
- `src/play.rs`: a ship being loaded, second by second.
- `src/picture.rs`: the ship, her cargo and crane, the gauge and the column at the right.
- `src/art.rs`: the surfaces of the cargo and the ship, worked out when the game starts.
- `src/scene.rs`: the light at each port, the sky and the sea.
- `src/ports.rs`: the coast at each port.
- `src/cat.rs`: the ship's cat.
- `src/main.rs`: the window, the header and input.
- `src/input.rs`, `src/pads.rs`, `src/touch.rs`: keys, controllers and fingers.
- `src/panels.rs`, `src/guide.rs`: the panels, and the "How to play" page.
- `src/settings.rs`: settings, statistics and files.
- `src/sound.rs`, `src/audio.rs`: the sounds and music, made in code, and playing them.
- `src/ui.rs`: text, colours and shapes.
- `src/update.rs`: looks for new versions and installs them, with a part for computers and one for Android.
- `src/android.rs`, `android/`: the Android app around the game.
- `src/icon.rs`, `build.rs`: the icon.
- `prototype/`: the web prototype where the rules were settled. `tests/prototype.rs` replays games played with it and expects the same numbers.
- `assets/`: the fonts (DejaVu Sans Bold, Lilita One and Nunito Sans) and their licences.

## Releases

Set the version in `Cargo.toml`, run `cargo build`, add a section to `CHANGELOG.md` and commit. When that reaches `main`, GitHub makes the release with those notes, and the game updates itself to it. The Android app is only added if the signing secret is there.
