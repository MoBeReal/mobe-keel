# MoBe Keel

A falling-crate puzzle game for Windows and Android about loading a ship. Fill the hold row by row, but watch the weight: she leans towards her heavier side, and if she leans too far she goes over.

![A ship at dusk, leaning a little to the left, with an iron crate on the crane, a cat on her rail and a castle behind her](docs/screenshot.png)

## Download

**Windows:** get the latest `MoBeKeel-…-windows-x64.exe` from [Releases](https://github.com/MoBeReal/mobe-keel/releases). There's nothing to install: put it anywhere and double-click it. Windows may warn about an unknown publisher the first time, because the program isn't digitally signed: choose **More info**, then **Run anyway**.

**Android:** open the `MoBeKeel-…-android.apk` from the same page. Android asks once to allow installing apps from your browser. You need Android 8 or later.

## How to play

- Turn each crate, choose its place and let it down into the hold.
- Tea weighs 1 a square, timber 2 and iron 4. The colour shows the weight, and weight near the hull tips her more than weight in the middle.
- The white needle shows the lean now, and the dashed marker shows it if you let the crate go where it is.
- A full row is stowed away for 100 points, two at once for 400 and three for 900. If the needle is in the green middle, it counts double.
- Bad crate? Throw it overboard. You start with three throws and earn another at each port, up to five.

**Calm harbour** has flat water, and gives you two crates to put her right when she leans into the red. In the **Storm sea**, waves rock her, the crane speeds up, and you have three seconds. The menu also chooses between Keel's own crates and the seven **Classic** shapes.

## Controls

| Action | Keyboard | Controller | Touch |
|---|---|---|---|
| Move the crate | Left, Right (or A, D) | Stick or direction pad | Drag |
| Turn it right | Up, X (or W) | A, right shoulder | Tap right of the ship's middle |
| Turn it left | Z | B, left shoulder | Tap left of the ship's middle |
| Lower it | Down (or S) | Down | Drag down |
| Let it go | Space | Y, or Up on the direction pad | Swipe down |
| Throw it overboard | C | X | Button |
| Pause | P or Esc | Start | Button |

M turns the music on or off, F11 is full screen, F12 saves a picture, and F1 shows how to play. Controllers don't work on Android yet.

If movement on the screen bothers you, turn **Motion** off with the wave button at the top. **Graphics** in the settings has a **Light** choice for slower devices.

## Updates

On Windows, the game downloads a newer version from GitHub when it starts and checks it. It runs the next time, or right away with the button in the menu. On Android, the menu shows an **Update** button. The settings can turn this off.

## Your data

On Windows, the ship being loaded, settings and statistics are in `%APPDATA%\MoBe Keel`. On Android they're in the app's own storage, which uninstalling erases. Nothing about you is sent anywhere.

## Build

Install [Rust](https://rustup.rs), then:

```
cargo run --release
```

See [DEVELOPING.md](docs/DEVELOPING.md) for Android, the code and releases, and [CHANGELOG.md](CHANGELOG.md) for what's new.

## License

[MIT](LICENSE). The look and much of the window code come from [MoBe Capsize](https://github.com/MoBeReal/mobe-capsize) and [MoBe Solitaire](https://github.com/MoBeReal/mobe-solitaire). The fonts have their own licenses, in `assets/`.
