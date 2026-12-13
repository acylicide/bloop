# Lua scripting

![Firefly Crossing open in MiniEngine, with the Script button in the header](firefly-crossing.png)

Open **Script** in the header. **Insert example** fills an empty script. **Check all** runs the setup code and, when there is a visible player, one test frame. **F5** starts a fresh session. Script errors appear in play and in the editor when you stop. The script is saved inside the level.

Select a pickup or any other object and choose **Add object script**. Each script has its own globals and persistent locals. The level runs first, then object scripts run in scene order with the same game table. Later writes win. Hidden and collected objects keep running. A script error stops all scripts for that session.

Object scripts use `function update(dt, game, this)`. The third argument contains the object's one-based ID, name, starting coordinates and state in `id`, `name`, `x`, `z`, `taken`, `hidden` and `extensions`. Collection becomes visible on the next frame. To open a gate for one specific pickup, attach this to that pickup.

```lua
function update(dt, game, this)
    game.hidden[game.objects["Gate"].id] = this.taken
end
```

For a level-wide mechanic, name a visible scenery block `Gate` and place a pickup in front of it. This script opens the gate after the first pickup and shows a hint until then.

```lua
function update(dt, game)
    local gate = game.objects.Gate
    game.hidden[gate.id] = game.score > 0
    if game.score == 0 then
        game.message = "Find a spark to open the gate."
    end
end
```

The engine calls `update(dt, game)` before movement each frame. `dt` is elapsed time in seconds. Use locals outside the function to keep state across frames. Pressing Stop discards runtime changes.

| Lua field | Meaning |
|---|---|
| `game.dx`, `game.dz` | Normalized movement input |
| `game.sprint`, `game.space`, `game.interact` | Shift held, Space held, E just pressed |
| `game.score`, `game.total` | Pickups collected and total at play start |
| `game.surface` | Ground, Grass, Sand or Water |
| `game.objects["Name"]` | First object with that name, with initial `x`, `z` and `id` |
| `game.hidden[id]` | Write true to disable rendering, collisions and pickups. Write false to restore. Applies to non-player objects. Write entries for any objects you want to change in the current frame. The resulting visibility persists across frames. |
| `game.x`, `game.z` | Set to teleport inside the level bounds |
| `game.lift` | Player height offset, −3 to 10. Only affects rendering. |
| `game.speed` | Movement multiplier from 0 to 8, resets to 1 each frame |
| `game.message` | On-screen text for this frame, up to 160 characters |

The script environment includes `math`, `pairs`, `ipairs`, `type`, `tostring`, `tonumber`, `assert` and `error`. It accepts Lua source up to 64 KiB per script, limits Lua memory to 8 MiB and allows 50,000 instructions shared across scripts per setup or frame. Scripts have no file or module loading API.
