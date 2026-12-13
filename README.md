# MiniEngine

MiniEngine is a desktop level editor and player for small 3D games with pixel-art rendering. Paint a landscape, place objects, script a mechanic in Lua, and press **F5** to play your level.

![Willow Creek open in the MiniEngine editor](docs/editor.png)

## Quick start

Install [Rust](https://rustup.rs/) and the native build tools for your platform. On Windows, install Visual Studio Build Tools with **Desktop development with C++**. See [Building and development](docs/development.md) for the full setup.

```sh
git clone https://github.com/unikqqe/miniengine.git
cd miniengine
cargo run --release --locked
```

The editor opens **Willow Creek**. Press **F5** to play, move with **WASD** or the arrow keys, hold **Shift** to sprint, and press **Esc** to return to editing.

## Sample levels

| Level | What to try |
| --- | --- |
| [Firefly Crossing](levels/firefly-crossing.mini.json) | Collect two sparks to summon a bridge, then open the level in the editor to see how its Lua script works. |
| [Sunmeadow](levels/sunmeadow.mini.json) | Collect five sparks to see the Traveler bloom. |
| [Amber Pines](levels/amber-pines.mini.json) | Explore a scene with an imported OBJ tent embedded in the level file. |

```sh
cargo run --release --locked -- --play levels/firefly-crossing.mini.json
cargo run --release --locked -- --open levels/amber-pines.mini.json
```

Use `--open` to edit a saved level and `--play` to launch it directly. In standalone play, press **R** to restart or **Esc** to exit.

## Documentation

- [Editor guide](docs/editor.md) — create a level, sculpt terrain, configure gameplay roles, and use editor shortcuts.
- [Lua scripting](docs/scripting.md) — write level and object scripts using the `game` and `this` APIs.
- [Assets and level files](docs/assets.md) — import OBJ, GLB, and PNG assets and share portable levels.
- [Bundle a level](docs/development.md#bundle-a-level) — build a game executable with the level embedded.
- [Building and development](docs/development.md) — build from source, navigate the code, and run tests or benchmarks.
- [Releases](https://github.com/unikqqe/miniengine/releases) — tagged source downloads.

MiniEngine grew out of [Sunmeadow](https://github.com/unikqqe/sunmeadow) and is built with [Bevy](https://bevy.org/) and [egui](https://github.com/emilk/egui). The bundled Geist fonts ship under the [SIL Open Font License](assets/fonts/LICENSE.txt).
