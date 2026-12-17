# bloop guide

[Back to bloop](../README.md)

bloop is a small, cute pixel 3D scene builder for beginners. This guide covers running it, building scenes, scripting in Lua and sharing what you make.

## Run

From this directory, build with Rust, Cargo and a C compiler. Lua 5.4 builds with the editor.

```sh
cargo run --release --locked
cargo run --release --locked -- --open levels/firefly-crossing.mini.json
cargo run --release --locked -- --play levels/amber-pines.mini.json
cargo run --release --locked -- --open levels/lantern-grove.mini.json
cargo run --release --locked -- --open levels/cedar-camp.mini.json
cargo run --release --locked -- --play levels/lily-pond-park.mini.json
cargo run --release --locked -- --play levels/lighthouse-point.mini.json
cargo run --release --locked -- --play levels/maple-isle.mini.json
```

The editor opens on a start screen with three starting places: **Empty meadow** has only the Traveler, **Cozy camp** is Cedar Camp, ready to decorate, and **Collect the sparks** is Willow Creek. **File → New level…** (**Ctrl+N**) brings the start screen back, and **Back to my level** or **Esc** closes it. In **Firefly Crossing**, collect two sparks on the west bank to summon the bridge. Open **Script** to see how the level handles the crossing, a timer and faster movement on sand.

On first launch, the Traveler hosts a quick tour. Follow the highlighted controls to add an object, edit its transform, paint terrain, playtest and save. The guide advances as you work. Use **Back** and **Next** to browse the steps or **Skip onboarding** to dismiss it. Reopen **Quick tour** from the top bar.

## Editor settings

Open **File > Settings** or press **Ctrl+,** while editing. Under **Appearance**, drag **Editor text** and **Script text** to preview the font sizes, and use the switches for **Compact spacing**, the **Status bar**, and **Frame rate and pixel size**, which adds FPS and the scene's size in pixels to the status bar. Every slider can be dragged, clicked, moved with the arrow keys or set by typing in the box beside it. Under **Motion and sound**, turn off **Sound effects** to silence the bloop when you add an object, or turn on **Reduce motion** to stop pops, bounces, sparkles and swaying pictures. **Apply** saves these preferences locally for all levels. **Reset defaults** (the circular arrow) restores the original values in the panel. **Cancel** or **Esc** discards pending changes.

## Hide panels

Open **View** in the top bar to show or hide **Objects**, **Add objects**, **Properties**, the toolbar and the status bar. The same menu has quick switches for **Sound effects**, **Reduce motion** and the frame rate. You can also click the **×** on a panel. **Hide all panels** (**Ctrl+H**) leaves only the scene and the top bar, and pressing it again restores your layout. bloop remembers the layout for all levels. Clicking **Terrain** shows **Properties** because the brushes live there. The quick tour temporarily shows every panel.

After you finish or skip the quick tour, bloop asks whether to share usage data. **No thanks** or **Esc** keeps telemetry off. To change your choice later, switch **Share usage data** under **Privacy** and click **Apply**. Resetting appearance defaults preserves your privacy choice.

If you opt in, bloop sends PostHog an editor launch event and one event the first time you playtest in that session. Events include the app version and a random ID that changes each session. They exclude level content, scripts and file paths. Standalone games and launches with `--open`, `--play`, `--capture` or `--benchmark` skip telemetry and the prompt.

After ten minutes with the editor in focus across sessions, bloop asks if you'd like to star the project on GitHub. The prompt waits until you finish playtesting. Choose **No thanks** or press **Esc** to dismiss it permanently. bloop saves the timer and your dismissal locally.

## Recover unsaved edits

Every ten seconds while you have unsaved changes, the editor checks for new edits and writes a local recovery draft in the background. The draft includes scripts and embedded assets, even for an untitled level. The editor keeps the asterisk beside the level name until you save or undo your changes.

After an interruption, choose **Recover draft** to open the latest available draft as an unsaved copy. Use **Save** to choose a destination. **Later** keeps the draft available under **File → Recover draft**. **Discard draft** deletes it. A successful manual save, undoing back to the saved state or deliberately discarding changes clears the current draft. Edits since the last completed draft can still be lost.

Drafts live in the `recovery` folder under bloop's local settings directory. On Windows this is `%LOCALAPPDATA%\bloop`. Elsewhere the editor uses `$XDG_CONFIG_HOME/bloop` or `~/.config/bloop`. Each open editor keeps its own draft. Player saves use a separate `progress` folder. Neither is included in level codes. If you used an earlier version, the old `MiniEngine` folder is renamed to `bloop` the first time the app starts, so your drafts and settings carry over.

## Share a level

Choose **File → Copy level code** and send the entire `MINI1:` code. It includes unsaved edits, scripts and embedded assets. Nothing is uploaded. If the code exceeds 1 MiB or your chat cuts it off, save and send the `.mini.json` file instead.

Copy the received code and choose **File → Paste level code**. The design opens as an unsaved copy. Choose **Save** to keep it. Review scripts from unfamiliar sources before playing them.

## Edit terrain

1. Open a level or pick a starting place. For an open map, choose **File → New level…**, pick **Empty meadow** and choose the **Flat** picture on the **Land** tab of **Properties**.
2. Select **Terrain** above the scene. **Properties** opens on its **Brushes** tab. Drag **Raise** or **Lower** to shape hills and valleys. Adjust **Brush size** and **Height per stroke**. Repeated strokes build up to three units above or below the starting height. **Flatten** returns the brush area to zero.
3. Paint **Grass**, **Dirt**, **Sand**, **Snow**, **Ice** or **Water**. **Ground** removes a surface. Water levels its banks at zero and blocks movement. To cross, place a bridge or paint a strip of **Ice** from bank to bank. **Undo** reverts a whole stroke.
4. Choose **Select** to work with objects. Their Y values are offsets from the ground. Add **Particles** from the library, then choose **Fireflies**, **Petals** or **Rain** under **Effect**. Move and scale the emitter like any other object.

Grass grows in varied tufts with wildflower patches. Sand picks up small stones. Dirt makes brown, speckled paths. Ice has pale cracks and streaks of reflected sky. Both follow the terrain and allow normal walking. Wider streams and ponds gain reeds, rocks and lily pads. These details come from the brush strokes, so you can repaint or erase them without managing extra objects. Scenery bridges keep the crossing clear.

Use **Terrain size** on the **Land** tab of **Properties** to set **Width** (12–64 units along X) and **Depth** (12–48 units along Z). Click a number to type it, or use **−** and **+**. Click **Resize terrain** to apply both values. Choose **Fit** to center the map and see the full extent. The default 28 × 19 grid has quarter-unit cells and playable limits of ±13.6 on X and ±9.3 on Z. Each edge keeps a small margin. Growing the map adds space around the center without moving objects or stretching brush strokes. Shrinking crops the outside of the canvas and is blocked if an object would be left outside. **Undo** restores the previous size and paint.

**Terrain** edits the current preset in place. Choose **Flat**, **Creek**, **Meadow** or **Studio** on the **Land** tab. Switching presets keeps your brush strokes and placed objects. To fill in part of the creek, paint **Ground** over the water before sculpting there.

## Trees, plants and rocks

Choose **Trees** on the object shelf to add a white-barked birch, broad maple, weeping willow or tall cypress. All four share the same green foliage and each has a leafless version. Toggle **Dead tree** under **Appearance** to switch in place while keeping the tree's position, size and collision radius.

The shelf also has a leaning palm, an autumn tree in orange, gold and red with leaves scattered at its feet, and a pink blossom tree that sheds petals on the grass.

Choose **Plants** for mushrooms, cattails, lavender and berry bushes, along with tall grass, a fern, a clump of sunflowers, a pumpkin patch, a cactus and a crop bed. **Crops** grows rows of **Wheat**, **Cabbage** or **Carrot**. It extends like a fence: **Bay width** and **Extra sections** lengthen the bed and **Depth** sets how far it reaches back. Cabbage and carrot beds have board edging, so turn off **Left edge** or **Right edge** where two beds meet. Beds and pumpkins follow the ground and collect snow.

Choose **Rocks** for six shapes in the same stone gray. The shelf includes a boulder, flat river rock, layered sandstone, basalt columns, a leaning crag and small cobbles. Scenery rocks follow slopes, sit at the waterline, take on warmer colors on sand and collect snow on their tops. Use **Extra sections** to extend a row. Each section follows its own patch of ground, including when rotated or scaled. Y still controls the height offset.

## Build a cabin or campsite

Open [Cedar Camp](../levels/cedar-camp.mini.json) for a playable example. Select **Build** on the shelf to add a wooden wall, window wall, door, wooden roof, fence, tent, campfire, camp log or firewood pile.

1. Turn on **Snap** and drag a wall, door or fence near another end post. Roof corners also snap to posts. Use the **90°** button beside **Rotation** for corners or type any angle.
2. **Bay width** sets the distance between posts. **Extra sections** repeats a bay up to 13 times along local X. The inspector shows the total span after scaling. Choose **Split bays** to edit pieces independently. The first bay keeps the original script.
3. Switch **Windows** on or off. Turn a single bay into a **Doorway** and choose **Start open** if needed. In play, **E** opens a nearby door. The door stays open while you stand in the opening. Fences have **Rails**, **Cross** and **Picket** styles.
4. For a six-by-four cabin, use three two-unit bays across the front and back and two along each side. Give the roof two extra sections and a **Depth** of 4. Roof Y starts at 2.5 to meet standard walls. For taller walls, set roof Y to wall Y plus 2.5 times the wall scale and height multiplier.
5. Choose **Gable**, **Shed** or **Flat**. Adjust **Rise** and **Overhang**. Disable **Left end** or **Right end** where roofs join. **Fill roof ends** closes the spaces under the slopes.

Scenery follows the ground after painting, moving, rotating or resizing. Posts sample the terrain independently. Exposed wood collects snow while tent canvas stays clear. Both warm on sand and darken near the waterline. **Lit** controls flames and sparks. A campfire placed directly in water goes out. Up to eight visible fires and lamps cast a warm glow at once.

![Cedar Camp with a timber cabin, fenced campsite and fire](cedar-camp.png)

## Build a village

Select **Village** on the shelf for stone and brick walls, stairs, window boxes, a well, a bench, a table, a barrel, a crate, a lantern, a street lamp, a market stall, a cart, a swing and a picnic cloth. **Landmarks** holds a ruined pillar, a statue, a shrine, a windmill, a gravestone, a fountain and a lighthouse.

1. Stone walls, brick walls, stairs, window boxes, benches, tables and market stalls are modular like cabin walls. Snap them end to end, set **Bay width** and **Extra sections**, or choose **Split bays**. Masonry stands 2.5 units tall, so it meets timber walls and roofs at the same height.
2. **Windows** adds a shuttered window to every bay of a stone or brick wall. To hang a planter under each sill, add a **Window box** at the same position, rotation and bay width. **Garden wall** turns the wall into a waist-high run with capped piers.
3. Each flight of **Stairs** climbs 1.2 units in six steps toward its back. In play, walk up from the front. Turn off **Left wall** or **Right wall** where a flight meets a wall. To keep climbing, place another flight at Y = 1.2 directly behind the first.
4. **Left arm** and **Right arm** shape bench ends. **Table setting** lays out bread, fruit, a jug and candles, and **Candles lit** lights them. **Produce** fills the market stall and **Cargo** loads the cart.
5. A **Swing** hangs one seat in each bay. Use **Extra sections** for a longer set. The **Picnic cloth** lies over bumps in the ground. Turn off **Picnic** under **Appearance** to clear away the basket, pie, sandwiches and lemonade.
6. Lanterns, street lamps, the shrine and the lighthouse have **Lit**. Lit lamps glow and warm nearby surfaces, sharing the eight-light limit with campfires. The lighthouse lamp reaches farthest, and its windows glow too.

Stone and brick walls follow the ground post by post and fill the gap under their footings with stone. Stairs, the well, benches, tables, stalls, street lamps, swings and landmarks stay level on slopes, and their bases reach down to lower ground. Stone and wood collect snow, warm on sand and darken near the waterline, like the camp pieces. The fountain's water keeps flowing in snow, and the picnic cloth stays clear.

## Build by the water

Paint a pond with the **Water** brush, then choose **Waterside** on the shelf for a boat, a dock, a pier and a pond bridge.

1. A **Boat** placed on water floats at the waterline and bobs gently, unless **Reduce motion** is on. On the bank it rests on the ground. **Oars** under **Appearance** adds oars, a coil of rope and a bailer.
2. The **Dock** is a landing stage with a ladder at its front. Place its back on the bank and turn it to face the water. Its lantern has **Lit**.
3. A **Pier** is modular like a fence. Set **Bay width** and **Extra sections** to reach farther out. Turn off **Back railing** or **Front railing** where boats tie up or another piece joins. Docks and piers share one deck height, so a pier can lead to a dock.
4. Choose a **Pond bridge** style under **Bridge style**: **Arched**, **Stone** or **Plank**. Use **Bay width** and **Extra sections** to span the pond. A stone bridge adds an arch for each bay.

In play, walk onto a dock, pier or pond bridge from the bank and cross over the water. Arched and stone bridges climb toward the middle. Piles and hulls darken only near the waterline, and decks stay level over water.

Three sample levels show these pieces in play. **Lily Pond Park** has a fountain plaza, swings, picnics, an arched bridge and a pond dock on a sunny afternoon. **Lighthouse Point** is a harbour at night, with a long pier, a jetty, moored boats, a lit lighthouse and a stone bridge to a shrine islet. **Maple Isle** is an autumn lake at sunset, with a swing and a picnic on an island between an arched bridge and a plank bridge, a fishing pier and a boathouse dock. Open any of them with **--open** to see how they are built.

## Weather, waterfalls and crossings

Use the **Weather** tab of **Properties** to pick the **Time of day** (**Day**, **Sunset** or **Night**) and mix rain, snowfall and fog. Wind changes the drift of rain, flakes and mist. Storm increases rainfall and gusts. **Lightning** controls storm flash strength. Set it to zero to disable flashes. Snowfall dusts surfaces visually. The **Snow** brush adds depth and records the last 32 footfalls during play.

Place a **Waterfall** as scenery at Y = 0. Its pool forms in front of the cliff and joins nearby water that overlaps the basin. Rotate and scale the object to aim the flow. Move, hide or remove it to reveal the original brush strokes. The pool blocks movement like painted water.

At default size, walk up a **High path** from either end along X, or walk under its center along Z. **Cave** leaves a passage along Z. **Overhang** also opens to the right. Rotate the object to change the passage direction. The default decks and rock roofs meet at Y = 2.4 on level ground. Put the player or a pickup at that height for the upper route, or at Y = 0 for the lower route. Leave enough headroom when scaling an opening.

## Make a playable level

1. Click a library tile to place it at the center of the view. Start with a Traveler, or give any visible object the **Player** role. Assigning a new player turns the previous one into scenery.
2. Select one object in the scene or the **Objects** list. Drag the object to move it. Drag the gold ring around its base to rotate it. The white pointer shows which way it faces. Drag either the red or blue cube outward or inward to resize uniformly. Drag the green cube up or down to change height only. **Snap** moves in half-unit steps and rotates in 15° steps. For exact values, type in **Position**, **Rotation** or **Size** under **Properties**. Right-click an object in the scene or the list, or click **⋯** on its row in the list, to rename, duplicate, center, hide, script or delete it. **Select all like this** picks every object of the same kind.
3. Assign **Pickup** to collectibles. Set **Hit radius** on scenery to make a circular obstacle in the XZ plane. A radius of zero allows passage. Water crossings follow the position, rotation, and scale of each visible scenery bridge.
4. Click **Play** to try the level. Play stays gray, with "Please assign a player before continuing" at the top of the view, until the level has a visible player: add the Traveler or set a visible object's game role to Player. Click **Stop** to return to the editor with the original placements and pickups intact. Movement and standalone controls are listed under [Shortcuts](#shortcuts).
5. Choose **Save** to keep a portable level. To play without the editor, pass the starting level after `--play`. Give the player the compiled executable and all linked level files.

![Amber Pines in standalone play, with a striped OBJ tent embedded in the level](play.png)

## Link levels and save progress

Try [Cedar Trail](../levels/cedar-trail.mini.json) with [Cedar Camp](../levels/cedar-camp.mini.json) in the same folder.

```sh
cargo run --release --locked -- --play levels/cedar-trail.mini.json
```

Press **E** at the campfire, collect a spark and press **R** to return to the fire. Follow both sparks east to the sign. Press **E** to enter Cedar Camp. Exit with **Esc** and run the same command again to resume there.

1. Save each area as a separate `.mini.json` file in the same folder. Give each a visible Player at its entrance. Keep the filenames when sharing. A level code contains only one area.
2. Select a scenery object. In its **Nearby** section, under **When E is pressed**, choose **Save checkpoint** to save at the player's position or **Go to another level** to link to another area. For another level, type just the filename in **Level to open**, such as `cedar-camp.mini.json`, or pick one of the levels in the same folder from the list. Folder paths are unsupported.
3. Set **Hint radius** beyond the object's hit radius. Leave the nearby message blank for a default prompt or write your own, including the E key. A custom HUD needs a `{message}` layer for prompts. The nearest hint wins. On a door, the action replaces normal opening.
4. Test with **Play**. **Stop** returns to the original design, including unsaved edits, and clears test progress. Use `--play` for saves that survive closing the game.

Entering an area starts it from its authored layout and saves a new checkpoint. **F6** replaces the checkpoint during gameplay. **R** restores it or restarts the level if none exists. **Shift+R** asks before clearing progress and returning to the first level. Screen and debugger restart buttons replay the current area from its entrance.

Each starting file path has one local save. Relaunch the same path to resume. Moving the starting file selects a different save. If the starting or saved area's file contents change, or the save is unreadable, the player reports the problem and starts at the beginning. Capture and benchmark runs skip disk saves. Games embedded through `run_game` can save by level content but have no folder for links.

### Carry values between areas in Lua

Use `game.progress` for shared values such as keys, quests or a running score. This example sends the player to camp on E after collecting a spark. Use it on a level with a pickup and no automatic End screen.

```lua
function update(dt, game)
    if game.score > 0 and not game.progress.foundSpark then
        game.progress.foundSpark = true
        game.checkpoint()
    elseif game.progress.foundSpark and game.interact then
        game.transition("cedar-camp.mini.json")
    end
end
```

Scripts in the next area can read `game.progress.foundSpark`. Store up to 128 entries with string keys of 1–64 bytes. Values can be booleans, finite numbers or strings up to 1,024 bytes. Assign `nil` to remove a key. Call `game.checkpoint()`, `game.transition(filename)` or `game.respawn()` on events. The last request in a successful frame wins.

Checkpoints restore the player, collected pickups, door states and movement, tint and visibility changes to placed objects in the current area. Lua locals and objects created by `game.create` start fresh. Use `game.progress` to recreate runtime objects or remember changes when revisiting an area. Pickups and score belong to each area.

## Customize an object without scripting

Select one object and open **Properties**. Its first tab shows the object, and **Land** and **Weather** hold the level's ground and sky. With nothing selected, the first tab is **Level**, with the level name and pixel size. Settings that need explaining have an **i** icon: point at it to read what they do. Drag a number to adjust it or click to type. The circular arrow on a card resets only that card, and **Undo** reverts an edit. Walls, roofs, fences and the other building pieces get a card named after the kind, with their style, **Bay width**, **Extra sections**, **Depth**, **Overhang**, **Rise** and options.

- **Transform** has a **Height** multiplier. Try 2 on a block to make it twice as tall while keeping the same footprint. A bridge's walking surface follows its new height.
- **Appearance** lets you tint built-in objects, imported models and sprites. Click the **Tint** swatch to pick from ready-made colors, a shade square and a rainbow, or type a hex code. White restores the original colors. Turn off **Cast shadow** for objects such as floating markers. Particles never cast shadows. Set **Effect speed** to 0% to pause them or 200% to double their speed.
- **Gameplay** changes with the role. Pick **Scenery**, **Player** or **Pickup** to see the relevant controls. Scenery also gets a **Nearby** card for **When E is pressed** and **Message when nearby**. Each radius shows the same colored ring the scene draws around the object.

| Role | Try this |
|---|---|
| Scenery | Add a signpost and type “Follow the river” in **Message when nearby**. Adjust **Hint radius** until the blue outline extends beyond the orange collision outline. Click **Play** and approach the sign to read it. |
| Pickup | Give a mushroom the Pickup role. Increase **Pickup radius** to make it easier to collect. The gold outline shows its reach. Set **Bob height** to zero to keep it still and enter a **Message on pickup** to show for two seconds. |
| Player | Set **Walk speed** and **Sprint speed** in units per second. Turn off **Face movement direction** to keep a sprite facing the camera as it moves. |

For a Traveler with the Player role, enable **Bloom after all pickups** to grow a flower when the level's last pickup is collected.

Size changes hit and pickup radii. Hint radius uses world units. The orange outline includes clearance for the player. If several hints overlap, the nearest one appears. A pickup message takes priority over hints, and a Lua message takes priority over both. Lua's `game.speed` multiplies the chosen walk or sprint speed.

## Design a level screen

Open **Level UI** and choose **Start**, **HUD** or **End**. Each has a template. Turn on **Show in game** for the screens you want. Older levels keep the original HUD until you enable a custom one. Open [Lantern Grove](../levels/lantern-grove.mini.json) to try all three screens, sound cues and a moving pickup.

- Add a **Text**, **Box** or **Button** from the tiles under **Add to this screen**. Drag a layer to move it; it snaps to the middle of the screen. Drag any corner to resize it. The inspector uses percentages of the viewport for position and size, and **Line up** moves a layer to an edge or the centre. Each layer's **⋯** menu has **Bring forward**, **Send backward**, **Duplicate** and **Delete**. The eye hides a layer from players without deleting it.
- The circular arrow on a screen's card restores its ready-made layout. **Show in game** can also be switched from the pill above the preview.
- Set the text size, colors, opacity and **Darken the game**. Text can include `{level}`, `{score}`, `{total}` and `{message}`, which the **Add a live value** buttons insert for you. Add a message layer if you want hints or Lua messages to appear in a custom HUD.
- **Start** waits for a button or Enter before running updates. **End** appears after collecting all pickups or setting `game.finish = true`. Enter or the default End button restarts gameplay. **Return to start** starts a fresh session with the opening screen.
- Set a HUD button to **Send to Lua** to read its original label as `game.button` for one update. For example, `if game.button == "Hint" then game.message = "Look east" end` displays a one-frame message. Store a timer in a local variable for a longer hint.
- Click **Play** to see your screens in action. The layouts and sound settings participate in undo, save and level sharing.

## Add sound

Open **Sound**. **Volume** sets how loud the game is, and the speaker button mutes it. Under **Game sounds**, pick the sound for **Start**, **Pickup**, **Finish** and **Music loop**; choosing one plays it once, the round button beside it previews or stops it, and **No sound** clears it. **Sound library** lists the built-in sounds and your own; click one to listen. Use **⋯** on your own sounds to rename or remove them, and **Ctrl+Z** brings a removed sound back. Scripts that use a sound's old name need updating after a rename. The four built-in sounds are Chime, Spark, Fanfare and Meadow. Import or drop a mono or stereo 16-bit PCM WAV file (8–96 kHz, up to 8 MiB each, 32 clips per level). Use a unique filename. The level embeds the audio and uses the filename without its extension in Lua.

Call `game.play("Chime")` for a single cue, `game.play("Meadow", true)` to loop or `game.stop("Meadow")` to stop that clip. Trigger these on events, since bloop calls update every frame. Up to 16 sounds can play together. Restarting or stopping play clears the mixer.

## Debug a level

Choose **Debug** during play to see the current frame, player coordinates, object counts, score and the latest 100 lines from Lua `print(...)`. Use **Pause** and **Step** to advance one 1/60-second simulation step at a time. The debugger works in the standalone player too, where **F3** opens it.

Lua errors pause play. The report shows the script, nearby source lines when available, recent output and an expandable stack trace. Copy the report, restart or continue with scripting disabled. In the editor, **Edit script** opens the failing source. **Check all** tests the first gameplay frame even when Start is enabled. File, import, missing-player and audio errors have separate dialogs.

## Script a mechanic

![The Lua script window in Firefly Crossing, with the bridge selected](firefly-crossing.png)

Open **Script** in the header. Choose **Level** or the selected object under **Script for**. **Insert example** fills an empty script, and **Guide** opens a scripting guide by topic beside the code, whose examples can be inserted at the text cursor or copied. **Check all** runs the setup code and, when there is a visible player, one test frame. A problem shows in the window with its script and line, a plain explanation, and **Go to line** or **Open script**. The meter at the bottom shows how much of the 64 KiB per script is used. **Play** starts a fresh session. Script errors appear in play and in the editor when you stop. The script is saved inside the level.

Select a pickup or any other object and choose **Add object script**. Each script has its own globals and persistent locals. The level runs first, then object scripts run in scene order with the same game table. Later writes win. Hidden and collected objects keep running. A script error stops all scripts for that session.

Object scripts use `function update(dt, game, this)`. The third argument contains the object's one-based ID, name, live coordinates and state in `id`, `name`, `x`, `y`, `z`, `tint`, `taken`, `hidden` and `extensions`. Collection becomes visible on the next frame. To open a gate for one specific pickup, attach this to that pickup.

```lua
function update(dt, game, this)
    game.hidden[game.objects["Gate"].id] = this.taken
end
```

Select a bridge, rock or block and adjust **Extra sections** from 0 to 12. Each step adds four planks and another rail span, another connected rock, or one unit of block length. Growth follows local X in both directions. Size still controls the entire object. Walking surfaces and collision areas extend with it.

For example, name a visible scenery block `Gate` and place a pickup in front of it. This script opens the gate after the first pickup and shows a hint until then.

```lua
function update(dt, game)
    local gate = game.objects.Gate
    game.hidden[gate.id] = game.score > 0
    if game.score == 0 then
        game.message = "Find a spark to open the gate."
    end
end
```

bloop calls `update(dt, game)` before movement each frame. `dt` is elapsed time in seconds. Use locals outside the function to keep state across frames. Pressing Stop discards runtime changes.

| Lua field | Meaning |
|---|---|
| `game.dx`, `game.dz` | Normalized movement input |
| `game.sprint`, `game.space`, `game.interact` | Shift held, Space held, E just pressed |
| `game.score`, `game.total` | Pickups collected and total including runtime pickups |
| `game.surface` | Ground, Grass, Dirt, Sand, Snow, Ice or Water on the terrain below the player |
| `game.objects["Name"]` | First object with that name. Shares live fields with the object script’s `this` |
| `game.hidden[id]` | Write true to disable rendering, collisions and pickups. Write false to restore. Applies to initially visible non-player objects and persists across frames. |
| `game.x`, `game.z` | Set to teleport inside the level bounds |
| `game.lift` | Player height offset, −3 to 10. Only affects rendering. |
| `game.speed` | Movement multiplier from 0 to 8, resets to 1 each frame |
| `game.message` | On-screen text for this frame, up to 160 characters |

### Move, tint and create objects

```lua
local orb, time = nil, 0
function update(dt, game)
    if not orb then
        orb = game.create("Spark", "Drifter", 0, 0, -3)
        orb.tint = {120, 225, 255}
        print("Created", orb.name, orb.id)
    end
    time = time + dt
    orb.x = math.sin(time) * 1.8
end
```

Assign `x`, `y`, `z`, `hidden` or a complete `tint = {r, g, b}` to an object or to `this`. Coordinates are absolute, with Y measured above the terrain. Player Y maps to `game.lift`. Tint channels range from 0 to 255. The helpers `game.move(ref, x, y, z)` and `game.tint(ref, r, g, b)` accept a name, one-based ID or object. Movement updates collision and pickup locations. The source level stays unchanged.

`game.create(kind, name, x, y, z)` returns a live object. Use a palette label such as `"Block"`, `"Pine"` or `"Spark"`, or an imported asset name. Built-in names take precedence. Choose a unique object name up to 128 bytes. Sparks count as pickups and other kinds spawn as scenery. The limits are 64 new objects per frame and 10,000 objects total, subject to the Lua memory budget.

The script environment includes `print`, `math`, `pairs`, `ipairs`, `type`, `tostring`, `tonumber`, `assert` and `error`. It accepts Lua source up to 64 KiB per script, limits Lua memory to 8 MiB and allows 50,000 instructions shared across scripts per setup or frame. Scripts have no file or module loading API.

## Shortcuts

| Action | Control |
|---|---|
| Play or stop | F5, or Esc to stop |
| Move and sprint in play | WASD or arrows, Shift to sprint |
| Use a door, checkpoint or exit | E |
| Set or restore a checkpoint in play | F6 or R |
| Clear progress and start over after confirmation | Shift+R |
| Exit the standalone player | Esc |
| Debug console in play | F3 |
| Save | Ctrl+S |
| Pan and zoom | Right or middle drag and scroll |
| Toggle individual objects | Ctrl+click in the scene or hierarchy |
| Select a range in hierarchy order | Shift+click, Ctrl+Shift+click to extend |
| Select all matching hierarchy entries | Ctrl+A outside text fields |
| Box select visible objects | Drag from empty space, Ctrl to toggle or Shift to add |
| Clear selection or exit painting | Esc |
| Focus selection | F or double-click the hierarchy entry |
| Toggle grid | G |
| Show or hide Objects, Add objects, Properties or the toolbar | Ctrl+1, 2, 3 or 4 |
| Hide all panels or restore them | Ctrl+H |
| Nudge the selection | Arrows, Shift for larger steps |
| Duplicate or remove the selection | Ctrl+D or Delete |
| Rename the selected object | F2 |
| Open the object menu | Right-click in the scene or hierarchy |
| Undo or redo | Ctrl+Z or Ctrl+Y |
| Start screen or open | Ctrl+N or Ctrl+O |
| Save as | Ctrl+Shift+S |
| Import | Ctrl+I or drop a file on the editor |

## Asset support

**Import** adds a reusable library entry and places an instance in the scene. The level stores the source bytes once per library entry. A saved level can reopen without access to the original files. The editor also accepts dropped level JSON files.

- **OBJ** supports triangle and polygon faces and optional RGB vertex colors.
- **GLB** supports static triangles from the default scene, embedded geometry, node transforms, base color factors, and vertex colors.
- **PNG** becomes an upright cutout sprite with transparent pixels skipped and adjacent equal pixels merged. Use images up to 256 × 256. Alpha below 128 is transparent.

Meshes are grounded, centered, normalized to a longest dimension of two units, and flat-shaded. External material files, texture maps, skeletal animation, and compressed geometry are unsupported. Each import is limited to 16 MiB and 300,000 triangles. Levels support 10,000 objects, 256 library imports, and up to 64 MiB of JSON. The editor keeps up to 64 history states and saves through a temporary file before replacing a level.

## Performance and checks

Built-in props share GPU meshes, backgrounds are cached by terrain, and the hierarchy draws only visible rows. The renderer shades four scene samples per logical pixel, resolves effects at the logical resolution, and scales with nearest sampling. A half-unit spatial grid indexes collisions and pickups once when play begins.

Values that change every frame, such as time, the Traveler, footprints, fires and weather, live in GPU buffers that the renderer rewrites each frame. The materials themselves never change, so Bevy doesn't re-specialize every mesh on every frame. The shelf thumbnails redraw at most 60 times a second, schedules run their systems on one thread, and a minimized window ticks at 60 updates a second instead of spinning. Undo, save and play copies of a level share every object that hasn't changed.

```sh
cargo test --release --locked
cargo test --release --locked benchmark_collision_queries -- --ignored --nocapture
cargo clippy --release --locked --all-targets -- -D warnings
cargo run --release --locked -- --benchmark
cargo run --release --locked -- --benchmark --reference
```

The collision benchmark compares 50,000 movement checks in a 10,000-object scene and asserts identical results. It reports grid build time separately. The frame benchmark disables VSync, warms up for 120 frames, then measures five seconds. The reference mode uses the same bloop level and editor, restores ten shadow samples for light scattering, and resolves at full viewport resolution. It measures those rendering changes within bloop. Results vary by hardware and scene.

Use `--capture path.png` to capture a rendered frame and exit. It also works with `--open` or `--play`.

### Local measurements

On an i7-14700K and RTX 4070 Ti, the default Willow Creek editor at 1440 × 900 with a 1130 × 605 viewport produced a median 1,043 FPS across three uncapped runs, up from 656 FPS before the shared shading buffers, thumbnail pacing and single-threaded schedules. CPU time per frame across all threads fell from 5.5 ms to 1.9 ms, and private memory fell from 745 MB to 702 MB. Reference mode produced 1,016 FPS. The lower sample count did not improve end-to-end editor FPS here. Normal VSync runs of the editor and standalone player each delivered about 144 FPS.

A 10,000-object level of low-poly props ran at 444 FPS, up from 101 FPS. Its undo history after 64 edits took 5 MB, down from 130 MB. Scenes dense with large trees are limited by GPU triangle throughput instead: the old oak alone has about 78,000 triangles.

In a separate CPU test, the 10,000-object spatial grid took 1.03 ms to build. The 50,000 collision queries took 2.52 ms with the grid and 84.13 ms with a full scan, a 33.4× query speedup. These measurements do not establish an overall 100× speedup.
