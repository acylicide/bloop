# Editor guide

Open MiniEngine and follow the in-app tour, or use these steps to build a level from scratch.

## Start from flat terrain

1. Choose **File → New level** or press **Ctrl+N**. Click **Level** in the inspector to rename it.
2. Select **Terrain** above the scene. Drag **Raise** or **Lower** to shape hills and valleys. Adjust **Brush radius** and **Height per stroke**. Repeated strokes build up to three units above or below the starting height. **Flatten** returns the brush area to zero.
3. Paint **Grass**, **Sand** or **Water**. **Ground** removes a surface. Water levels its banks at zero and blocks movement. Span both banks with a scenery bridge to cross. Ctrl+Z undoes a whole stroke.
4. Press **Esc** or choose **Select** to work with objects. Their Y values are offsets from the ground. Add **Particles** from the library, then choose **Fireflies**, **Petals** or **Rain** under **Effect**. Move and scale the emitter like any other object.

Grass grows in varied tufts with wildflower patches. Sand picks up small stones. Wider streams and ponds gain reeds, rocks and lily pads. These details come from the brush strokes, so you can repaint or erase them without managing extra objects. Scenery bridges keep the crossing clear.

The playable surface spans X from −13.6 to 13.6 and Z from −9.3 to 9.3. The editable grid has quarter-unit cells. **Terrain** switches the background to **Flat** and keeps placed objects. The Creek, Meadow and Studio presets remain available under **Environment**. Switching presets preserves the custom canvas.

## Make a playable level

1. Click a library tile to place it at the center of the view. Start with a Traveler, or give any visible object the **Player** role. Assigning a new player turns the previous one into scenery.
2. Drag objects across the terrain. Drag or type in the inspector to edit X, Y, Z, yaw, and uniform scale. Use **Snap** for half-unit placement. Select overlapping objects from the hierarchy.
3. Assign **Pickup** to collectibles. Set **Hit radius** on scenery to make a circular obstacle in the XZ plane. A radius of zero allows passage. Water crossings follow the position, rotation, and scale of each visible scenery bridge.
4. Press **F5** to play. Move with WASD or arrows and hold Shift to sprint. **Esc** returns to the editor with the original placements and pickups intact. In standalone play, **R** restarts the level and **Esc** exits.
5. Save a portable level with **Ctrl+S**. To play without the editor, pass the saved path after `--play`. Share the executable and level file, or [bundle the level](development.md#bundle-a-level) in a game executable.

![Amber Pines in standalone play, with a striped OBJ tent embedded in the level](play.png)

## Customize an object

Select one object and open **Properties**. Drag a number to adjust it or click to type. Hover over a control for a tip. **Reset** affects only its section, and Ctrl+Z undoes an edit.

- **Transform** has a **Height ×** multiplier. Try 2 on a block to make it twice as tall while keeping the same footprint. A bridge's walking surface follows its new height.
- **Appearance** lets you tint built-in objects, imported models and sprites. White restores the original colors. Turn off **Cast shadow** for objects such as floating markers. Particles never cast shadows. Set **Effect speed** to 0% to pause them or 200% to double their speed.
- **Gameplay** changes with the role. Switch roles to see the relevant controls.

| Role | Try this |
|---|---|
| Scenery | Add a signpost and type “Follow the river” in **Message when nearby**. Adjust **Hint radius** until the blue outline extends beyond the orange collision outline. Press F5 and approach the sign to read it. |
| Pickup | Give a mushroom the Pickup role. Increase **Pickup radius** to make it easier to collect. The gold outline shows its reach. Set **Bob height** to zero to keep it still and enter a **Message on pickup** to show for two seconds. |
| Player | Set **Walk speed** and **Sprint speed** in units per second. Turn off **Face movement direction** to keep a sprite facing the camera as it moves. For a Traveler, enable **Bloom after all pickups** to grow a flower after the last collectible. |

Scale changes hit and pickup radii. Hint radius uses world units. The orange outline includes clearance for the player. If several hints overlap, the nearest one appears. A pickup message takes priority over hints, and a Lua message takes priority over both. Lua's `game.speed` multiplies the chosen walk or sprint speed.

### Extend a prop

Select a bridge, boulder or block and adjust **Extra sections** from 0 to 12. Each step adds four planks and another rail span, another connected boulder, or one unit of block length. Growth follows local X in both directions. Scale still controls the entire object. Walking surfaces and collision areas extend with it.

## Shortcuts

| Action | Control |
|---|---|
| Pan and zoom | Right or middle drag and scroll |
| Toggle individual objects | Ctrl+click in the scene or hierarchy |
| Select a range in hierarchy order | Shift+click, Ctrl+Shift+click to extend |
| Select all matching hierarchy entries | Ctrl+A outside text fields |
| Box select visible objects | Drag from empty space, Ctrl to toggle or Shift to add |
| Clear selection or exit painting | Esc |
| Focus selection | F or double-click the hierarchy entry |
| Toggle grid | G |
| Nudge the selection | Arrows, Shift for larger steps |
| Duplicate or remove the selection | Ctrl+D or Delete |
| Undo or redo | Ctrl+Z or Ctrl+Y |
| New or open | Ctrl+N or Ctrl+O |
| Save as | Ctrl+Shift+S |
| Import | Ctrl+I or drop a file on the editor |
