# MoBe Keel

A falling-crate puzzle game for Windows and Android, written in Rust, about loading a ship. Fill the hold row by row, but watch the weight: she leans towards her heavier side, and if she leans too far she goes over.

![A ship at dusk, leaning a little to the left, with an iron crate on the crane, a cat on her rail and a castle behind her](docs/screenshot.png)

## Download

Get the latest `MoBeKeel-…-windows-x64.exe` from [Releases](https://github.com/MoBeReal/mobe-keel/releases). There's nothing to install: put it anywhere and double-click it. Windows may warn about an unknown publisher the first time, because the program isn't digitally signed: choose **More info**, then **Run anyway**.

On a phone or tablet with Android 8.0 or later, get `MoBeKeel-…-android.apk` from the same page and open it. Android asks once whether your browser may install apps.

## Updates

When the game starts, it looks on GitHub for a newer version, downloads it in the background, checks its checksum and puts it in the place of the old program. Then a button in the menu restarts the game with it, and your ship waits for you. If you leave the button alone, the new version starts the next time. **Update by itself** in the settings turns this off, and **Check for updates** looks for a new version right away. Nothing about you is sent along.

On Android, the menu shows an **Update** button when there is a new version. Nothing is downloaded before you press it, and Android asks before it installs the app.

## Build it yourself

```
cargo run --release
```

The program is written to `target\release\mobe-keel.exe`. It's a single file that needs nothing else. The first build needs an internet connection.

- `cargo run --release -- --seed 2026` starts the first ship with a given series of crates.
- `cargo test` runs the tests.

`android/build.sh` builds the Android app. The top of that file says what it needs. To see the phone's screens on a computer, run `cargo run` with `KEEL_TOUCH=2` and make the window high and narrow: the mouse is your finger.

On Linux, install the ALSA and udev development packages first (`libasound2-dev` and `libudev-dev` on Ubuntu).

## Rules

- Turn each crate, choose its place and let it down into the hold, which is 12 wide and 20 high.
- Tea weighs 1 a square, timber 2 and iron 4. The colour shows the weight.
- The menu has two kinds of crates: **Keel**, the game's own, and **Classic**, the seven shapes of four squares that you may know from other games.
- A row filled from side to side is stowed away below for 100 points. Two rows at once score 400, and three 900.
- **The ship leans towards her heavier side.** Weight near the hull tips her more than weight in the middle. The white needle shows the lean now, and the dashed marker shows it if you let the crate go where it is.
- If the needle is in the green middle once a row is stowed, the row counts double.
- Bad crate? Throw it overboard. You start with three throws and earn another at each port (every six rows), up to five.
- The game also ends when the hold is too full for the next crate.

The voyage calls at nine ports, each with its own coast, light and passing ships, and then starts again from home.

There are two seas:

- **Calm harbour:** flat water and slow crates. If she leans into the striped red, you have two crates to put her right. A very bad lean tips her at once.
- **Storm sea:** waves rock her, the crane speeds up from port to port, and she can stand the red for only three seconds.

## Controls

| Action | Keyboard | Controller |
|---|---|---|
| Move the crate | Left, Right (or A, D) | Stick or direction pad |
| Turn it | Up, X (or W) | A, right shoulder |
| Turn it back | Z | B, left shoulder |
| Lower it | Down (or S) | Down |
| Let it go | Space | Y, or Up on the direction pad |
| Throw it overboard | C, or the button | X |
| Pause | P or Esc | Start |
| Music on or off | M | |
| Full screen | F11 | |
| Save a picture of the ship | F12 | |
| How to play | F1 | |

On a touch screen, drag the crate left or right, and it goes as far as your finger. Drag down to lower it, and swipe down to let it go. Tap to the right of the ship's middle to turn it to the right, and to the left to turn it to the left. The buttons at the bottom do the same, and the settings can hide them.

The panels work with the mouse, the arrow keys and Enter, or a controller. The game pauses by itself when you switch to another window.

If movement on the screen bothers you, turn **Motion** off with the wave button at the top. The ship stays upright and the water still, and the needle goes on showing the lean.

On a computer or phone that can't keep up, the game draws a simpler sky and sea by itself. **Graphics** in the settings chooses instead: **Light** always draws the simple picture, and on a phone with a fine screen also fewer pixels.

The ship being loaded, settings and statistics are kept in `%APPDATA%\MoBe Keel`. Set `KEEL_DIR` to use another folder. Pictures saved with F12 go to `MoBe Keel` in your Pictures folder.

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

`.github/workflows/build.yml` builds and tests the game on Windows for every push, and builds the Android app. To publish a new version, raise `version` in `Cargo.toml` and describe it in `CHANGELOG.md`: when that reaches `main`, the release is made, and the game updates itself to it. The Android app is only added if the repository has the secret `ANDROID_KEY`, which the top of that file describes.

The look and much of the window code come from [MoBe Capsize](https://github.com/MoBeReal/mobe-capsize) and [MoBe Solitaire](https://github.com/MoBeReal/mobe-solitaire).

## License

[MIT](LICENSE). The bundled fonts have their own licences, in `assets/`.
