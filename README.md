# bloop

bloop is a small, cute pixel 3D scene builder for beginners. Paint terrain, place objects, and script interactions in Lua, then jump in and play.

![Cedar Camp in the bloop editor, with a timber cabin, tent, and campfire](docs/cedar-editor.png)

## Quick start

Install [Rust](https://rustup.rs/) and a C compiler. On Windows, select **Desktop development with C++** in Visual Studio Build Tools.

```sh
git clone https://github.com/acylicide/bloop.git
cd bloop
cargo run --release --locked
```

The editor opens on a start screen. Pick **Empty meadow**, **Cozy camp** or **Collect the sparks**, then click **Play** to explore and **Stop** to get back to editing. The [shortcuts](docs/guide.md#shortcuts) list the movement controls.

## Sample levels

| [Firefly Crossing](levels/firefly-crossing.mini.json) | [Lantern Grove](levels/lantern-grove.mini.json) |
| --- | --- |
| ![The Traveler beside a river in Firefly Crossing](docs/firefly-play.png) | ![Lantern Grove’s custom start screen](docs/lantern-grove.png) |
| Collect two sparks on the west bank to summon a bridge. | Follow a moving spark and try the custom game screens. |

Open [Cedar Camp](levels/cedar-camp.mini.json) to edit the cabin pictured above, or explore [Amber Pines](levels/amber-pines.mini.json) to see an imported OBJ tent.

Start [Cedar Trail](levels/cedar-trail.mini.json) and press **E** at the campfire to set a checkpoint. Follow the sparks east and press **E** at the sign to enter Cedar Camp. Keep both files together. Run the same `--play` command again to resume.

```sh
cargo run --release --locked -- --open levels/cedar-camp.mini.json
cargo run --release --locked -- --play levels/firefly-crossing.mini.json
cargo run --release --locked -- --play levels/cedar-trail.mini.json
```

## Documentation

[Link levels and save progress](docs/guide.md#link-levels-and-save-progress) · [Recover unsaved edits](docs/guide.md#recover-unsaved-edits)

[Editor guide](docs/guide.md) · [Lua scripting](docs/guide.md#script-a-mechanic) · [Shortcuts](docs/guide.md#shortcuts) · [Assets](docs/guide.md#asset-support) · [Development](docs/guide.md#performance-and-checks)

Built with [Bevy](https://bevy.org/) and [egui](https://github.com/emilk/egui). Geist fonts are licensed under the [SIL Open Font License](assets/fonts/LICENSE.txt). [Lucide](https://lucide.dev/) icons are licensed under the [ISC License](assets/fonts/LUCIDE-LICENSE.txt).

## License

bloop is licensed under the [Apache License 2.0](LICENSE). You can use, change and share it, as long as you keep the license and the credit in [NOTICE](NOTICE).

The mascot logo (`assets/logo.png`) is not covered by this license. Fonts and libraries keep their own licenses.
