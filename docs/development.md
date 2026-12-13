# Building and development

## Build from source

Use Rust 1.89 or newer, Cargo, and a native C compiler. Cargo builds the bundled Lua 5.4 code as part of the application. MiniEngine uses Bevy and requires a graphics-capable desktop session to launch.

- **Windows** — Use the Rust MSVC toolchain and install Visual Studio Build Tools with **Desktop development with C++**. This release was verified on Windows x64 with Rust 1.94.1.
- **Linux** — Set up the compiler, graphics, and windowing libraries using [Bevy’s Linux dependencies guide](https://github.com/bevyengine/bevy/blob/v0.18.1/docs/linux_dependencies.md). MiniEngine enables the X11 backend. Linux builds are unverified for this release.
- **macOS** — Install the Xcode command line tools with `xcode-select --install`. macOS builds are unverified for this release.

From the repository root, run:

```sh
cargo build --release --locked
cargo run --release --locked
```

The executable is `target/release/miniengine.exe` on Windows and `target/release/miniengine` on Unix-like systems. It embeds the shaders and fonts. Pass a level path as a separate argument, quoting paths that contain spaces.

| Argument | Effect |
| --- | --- |
| `--open PATH` | Open a saved level in the editor. |
| `--play PATH` | Start a saved level directly in the player. |
| `--capture PATH` | Save a rendered frame to a PNG and exit. Combine with `--open` or `--play` to capture a specific level. |
| `--benchmark` | Disable VSync, warm up for 120 frames, then measure frame rate for roughly five seconds. |
| `--benchmark --reference` | Benchmark the same scene with full-viewport resolve and ten shadow samples for light scattering. |

## Bundle a level

A Rust binary can embed a saved MiniEngine level and launch it directly with `miniengine::run_game`. Create a Cargo binary project, save or copy a level such as [Sunmeadow](../levels/sunmeadow.mini.json) into its root as `my-level.mini.json`, and add this dependency to its `Cargo.toml`.

```toml
[dependencies]
miniengine = { git = "https://github.com/unikqqe/miniengine.git", tag = "v0.2.0" }
```

Set `src/main.rs` to:

```rust
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    miniengine::run_game("My Game", include_bytes!("../my-level.mini.json"))
}
```

Build with `cargo build --release`. The executable contains the level, its scripts, and its imported assets. Save changes in the editor and rebuild to update the embedded level. Players can press **R** to restart and **Esc** to exit.

## How the engine fits together

- [`lib.rs`](../src/lib.rs) configures the Bevy app and exposes `run_editor` and `run_game`. [`main.rs`](../src/main.rs) launches the editor binary, which accepts level paths and capture or benchmark arguments.
- [`ui.rs`](../src/ui.rs), [`viewport.rs`](../src/viewport.rs), and [`editor.rs`](../src/editor.rs) manage the editor, brush input, selection, and undo history.
- [`level.rs`](../src/level.rs) defines the saved scene and the play session. A session tracks movement, pickup state, and collisions separately from the editor.
- [`files.rs`](../src/files.rs) validates and saves level JSON. [`import.rs`](../src/import.rs) converts supported asset formats into meshes and reconstructs meshes from data embedded in saved levels.
- [`script.rs`](../src/script.rs) runs level and object callbacks in a per-session Lua state. Each frame passes movement inputs and scene state to the scripts before the player moves.
- [`render.rs`](../src/render.rs) builds and updates the scene for Bevy. The [WGSL shaders](../assets/) shade the scene and resolve its pixel-art presentation. Built-in props reuse meshes, and the renderer caches terrain backgrounds.

## Checks and benchmarks

```sh
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
cargo test --release --locked benchmark_collision_queries -- --ignored --nocapture
cargo run --release --locked -- --benchmark
cargo run --release --locked -- --benchmark --reference
```

The collision benchmark compares 50,000 movement checks in a 10,000-object scene and checks that the spatial grid and a full scan agree. It reports index build time separately. Frame benchmarks measure the editor or player on your machine, so record the level, viewport size, GPU, and execution mode when comparing runs.
