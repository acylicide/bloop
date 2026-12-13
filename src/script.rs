//! Each play session owns an isolated Lua state. Only plain values cross into
//! the simulation. Never expose the editor, filesystem, or the real globals.
use crate::level::*;
use bevy::math::{Vec2, vec2};
use mlua::{ChunkMode, Error, Function, HookTriggers, Lua, Result, StdLib, Table};

pub const MAX_BYTES: usize = 64 * 1024;
pub const OBJECT_EXAMPLE: &str = r#"function update(dt, game, this)
    if this.taken then
        game.message = this.name .. " collected"
    end
end
"#;
pub const EXAMPLE: &str = r#"-- Hold Space for a short dash. Sand slows you down.
local dash, cooldown = 0, 0
function update(dt, game)
    cooldown = math.max(0, cooldown - dt)
    if game.space and cooldown == 0 then
        dash, cooldown = 0.18, 1.2
    end
    dash = math.max(0, dash - dt)
    game.speed = dash > 0 and 3 or (game.surface == "Sand" and 0.5 or 1)
    game.message = cooldown == 0 and "Space to dash" or "Recharging..."
end
"#;

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub dt: f32,
    pub dir: Vec2,
    pub sprint: bool,
    pub space: bool,
    pub interact: bool,
}

pub struct Runtime {
    lua: Lua,
    updates: Vec<(Option<usize>, Function)>,
    objects: Table,
}

pub fn check(level: &Level) -> String {
    if level.script.trim().is_empty() && level.objects.iter().all(|o| o.script.trim().is_empty()) {
        return "No script".into();
    }
    if let Some(mut game) = Play::start(level) {
        game.update(
            level,
            Input {
                dt: 1. / 60.,
                ..Default::default()
            },
        );
        return game
            .script_error
            .map_or_else(|| "Ready to play".into(), |e| format!("Error · {e}"));
    }
    match Runtime::new(level) {
        Ok(_) => "Loaded. Add a player to test.".into(),
        Err(e) => format!("Error · {e}"),
    }
}

fn budget(lua: &Lua) -> Result<()> {
    lua.set_hook(HookTriggers::new().every_nth_instruction(50_000), |_, _| {
        Err(Error::runtime("Script exceeded 50,000 instructions"))
    })
}

impl Runtime {
    pub fn new(level: &Level) -> Result<Option<Self>> {
        if level.script.trim().is_empty()
            && level.objects.iter().all(|o| o.script.trim().is_empty())
        {
            return Ok(None);
        }
        if level.script.len() > MAX_BYTES {
            return Err(Error::runtime("Script exceeds 64 KiB"));
        }
        let lua = Lua::new_with(StdLib::MATH, Default::default())?;
        lua.set_memory_limit(8 * 1024 * 1024)?;
        let mut updates = Vec::new();
        budget(&lua)?;
        for (id, source) in std::iter::once((None, &level.script)).chain(
            level
                .objects
                .iter()
                .enumerate()
                .map(|(i, o)| (Some(i), &o.script)),
        ) {
            if source.trim().is_empty() {
                continue;
            }
            if source.len() > MAX_BYTES {
                return Err(Error::runtime("Script exceeds 64 KiB"));
            }
            let name = id.map_or_else(
                || "level.lua".to_owned(),
                |i| format!("object-{}-{}.lua", i + 1, level.objects[i].name),
            );
            let env = lua.create_table()?;
            for key in [
                "math", "pairs", "ipairs", "type", "tostring", "tonumber", "assert", "error",
            ] {
                env.set(key, lua.globals().get::<mlua::Value>(key)?)?;
            }
            lua.load(source)
                .set_name(&name)
                .set_mode(ChunkMode::Text)
                .set_environment(env.clone())
                .exec()?;
            let update = env
                .get::<Function>("update")
                .map_err(|_| Error::runtime(format!("{name}: Define function update(dt, game)")))?;
            updates.push((id, update));
        }
        let objects = lua.create_table()?;
        for (i, o) in level.objects.iter().enumerate() {
            if !objects.contains_key(o.name.as_str())? {
                let obj = lua.create_table()?;
                obj.set("x", o.position[0])?;
                obj.set("z", o.position[2])?;
                obj.set("id", i + 1)?;
                objects.set(o.name.as_str(), obj)?;
            }
        }
        Ok(Some(Self {
            lua,
            updates,
            objects,
        }))
    }

    pub fn tick(&self, level: &Level, play: &mut Play, input: Input) -> Result<f32> {
        let game = self.lua.create_table()?;
        game.set("x", play.pos.x)?;
        game.set("z", play.pos.y)?;
        game.set("lift", play.lift)?;
        game.set("speed", 1.)?;
        game.set("dx", input.dir.x)?;
        game.set("dz", input.dir.y)?;
        game.set("sprint", input.sprint)?;
        game.set("space", input.space)?;
        game.set("interact", input.interact)?;
        game.set("score", play.score)?;
        game.set("total", play.total)?;
        game.set("surface", format!("{:?}", play.surface(level, play.pos)))?;
        game.set("objects", self.objects.clone())?;
        let hide = self.lua.create_table()?;
        game.set("hidden", hide.clone())?;
        budget(&self.lua)?;
        for (id, update) in &self.updates {
            if let Some(i) = *id {
                let o = &level.objects[i];
                let this = self.lua.create_table()?;
                this.set("id", i + 1)?;
                this.set("name", o.name.as_str())?;
                this.set("x", o.position[0])?;
                this.set("z", o.position[2])?;
                this.set("taken", play.pickup_age(i).is_some())?;
                this.set("hidden", play.hidden[i])?;
                this.set("extensions", o.extensions)?;
                update.call::<()>((input.dt, game.clone(), this))?;
            } else {
                update.call::<()>((input.dt, game.clone()))?;
            }
        }

        let number = |name| -> Result<f32> {
            let v = game.raw_get::<f32>(name)?;
            if v.is_finite() {
                Ok(v)
            } else {
                Err(Error::runtime(format!("Invalid game.{name}")))
            }
        };
        let limit = level.field.limit();
        let pos = vec2(number("x")?, number("z")?).clamp(-limit, limit);
        let speed = number("speed")?.clamp(0., 8.);
        let lift = number("lift")?.clamp(-3., 10.);
        let message = game
            .raw_get::<Option<String>>("message")?
            .unwrap_or_default();
        for entry in hide.pairs::<usize, bool>() {
            let (id, hidden) = entry?;
            if id == 0 || id > play.hidden.len() {
                return Err(Error::runtime("Unknown object id in game.hidden"));
            }
            if id - 1 != play.player {
                play.hidden[id - 1] = hidden;
            }
        }
        play.pos = pos;
        play.lift = lift;
        play.message = message.chars().take(160).collect();
        Ok(speed)
    }
}
