# BebyTemplate (Bevy + Rust)

Basic cross-platform game template built with **Bevy** and **Rust**.

Targets:
- **Windows (PC)**
- **Web (browser / WASM)**
- **Android**

## What this template includes

- **Audio playback (.wav / .mp3)**: `src/audio.rs`
  - Loads `assets/audio/click.wav` and `assets/audio/music.mp3`
  - Plays SFX/music via Bevy `AudioPlayer`
- **PNG image rendering**: `src/assets_loader.rs`, `src/spritebatch.rs`
  - Loads `assets/images/player.png` and `assets/images/tiles.png`
- **Dialog text UI**: `src/dialog.rs`
  - Show/hide dialog events, simple on-screen dialog box
- **Font loading**: `src/assets_loader.rs` + `src/dialog.rs`
  - Loads `assets/fonts/FiraSans-Bold.ttf` (falls back to default font if missing)
- **JSON read/write**: `src/save.rs`
  - Native: reads/writes `savegame.json`
  - Web: uses browser `localStorage`
- **Sprite batch example**: `src/spritebatch.rs`
  - Spawns many sprites sharing the same texture (Bevy batches compatible 2D sprites automatically)
- **Shader loading (custom Material2d)**: `src/spritebatch.rs` + `assets/shaders/tint.wgsl`
- **Memory/load-unload support**: `src/assets_loader.rs`, `src/audio.rs`, `src/spritebatch.rs`
  - Assets are loaded as handles and unloaded by dropping handles/despawning entities
- **Keyboard input mapped to logical actions**: `src/input.rs`
  - Gameplay code checks actions (`Up/Down/Left/Right/Confirm/Cancel/Pause`) instead of raw keys

## Project layout

```text
.
├── assets/
│   ├── audio/        # .wav / .mp3
│   ├── data/         # json
│   ├── fonts/        # .ttf / .otf
│   ├── images/       # .png
│   └── shaders/      # .wgsl
├── mobile/           # Android launcher crate
├── src/
│   ├── lib.rs        # shared game entry (run())
│   ├── main.rs       # desktop/web entry
│   ├── assets_loader.rs
│   ├── audio.rs
│   ├── dialog.rs
│   ├── input.rs
│   ├── save.rs
│   └── spritebatch.rs
├── index.html        # Trunk web shell
├── Trunk.toml
└── Cargo.toml
```

## Toolchain installed on this machine

The required tools have been installed and verified on this Windows machine:

- Rust/Cargo via `rustup` (`stable-x86_64-pc-windows-msvc`)
- Web target: `wasm32-unknown-unknown`
- `trunk` (web dev server/build tool)
- Android SDK command-line tools, platform 34, build-tools 34.0.0, NDK 27.2.12479018
- Java 17 (needed by Android SDK tools)
- `cargo-apk`
- Android Rust target: `aarch64-linux-android`

Environment variables were set for the current Windows user:
- `ANDROID_HOME=C:\Android\Sdk`
- `ANDROID_NDK_HOME=C:\Android\Sdk\ndk\27.2.12479018`
- `JAVA_HOME=C:\Program Files\Microsoft\jdk-17.0.21.103-hotspot`
- `%USERPROFILE%\.cargo\bin`, SDK tools, and NDK tools added to `Path`

> Open a new PowerShell/terminal window for these environment variables to take effect.

## Build verification already done

- Desktop: `cargo build` succeeded
- Web: `trunk build` succeeded (outputs in `dist/`)
- Android APK: `cargo apk build -p beby_template_mobile` succeeded (output in `target/debug/apk/`)

## Prerequisites (if setting up another machine)

- Rust stable (latest recommended)
- For web:
  - `rustup target add wasm32-unknown-unknown`
  - `cargo install trunk`
- For Android:
  - Android SDK/NDK
  - `cargo install cargo-apk`
  - Rust Android target: `rustup target add aarch64-linux-android`
  - Java 17 for Android SDK command-line tools

## Run (Windows / Desktop)

```powershell
cargo run
```

## Run (Web)

```powershell
trunk serve
```

Then open the local URL shown by Trunk (default `http://127.0.0.1:8080`).

## Run (Android)

```powershell
cargo apk run -p beby_template_mobile
```

> Android setup depends on your local SDK/NDK configuration. The `mobile/` crate provides the Bevy mobile entry point and Android metadata.

## Demo controls

- **WASD / Arrow keys**: movement action (mapped in `src/input.rs`, logged as axis)
- **Enter / Space**: `Confirm` action (plays click SFX event + shows dialog)
- **Esc / Backspace**: `Cancel` action (dismiss dialog)
- **F5**: save JSON
- **F9**: load JSON
- **B**: spawn sprite batch + shader quad (requires `assets/images/player.png`)
- **U**: unload/despawn batch

## Input mapping

Logical actions are defined in `src/input.rs`:

- `Up` -> `W`, `ArrowUp`
- `Down` -> `S`, `ArrowDown`
- `Left` -> `A`, `ArrowLeft`
- `Right` -> `D`, `ArrowRight`
- `Confirm` -> `Enter`, `Space`
- `Cancel` -> `Escape`, `Backspace`
- `Pause` -> `Escape`, `P`

Use `InputMap::rebind(...)` to change bindings at runtime (for settings menus).

## Notes

- Bevy version is pinned to `0.15` in `Cargo.toml`. If you upgrade Bevy, check API changes (audio, rendering, and asset APIs can change between releases).
- The template references sample asset names; add your own files under `assets/`.
- For production Android saves, use an app-private storage path provided by the Android activity instead of the current working directory.
- For web audio, browsers may require a user gesture before sound can play.
