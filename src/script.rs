//! Each play session owns an isolated Lua state. Only plain values cross into
//! the simulation. Never expose the editor, filesystem, or the real globals.
use crate::progress::{Request as Travel, Value, Values};
use crate::{level::*, sound::Request};
use bevy::math::{Vec2, vec2};
use mlua::{ChunkMode, Error, ErrorContext, Function, HookTriggers, Lua, Result, StdLib, Table};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
};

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
    values: Table,
    begin: Function,
    kinds: HashMap<String, Kind>,
    log: Arc<Mutex<VecDeque<String>>>,
}

pub fn error_object(message: &str) -> Option<usize> {
    message
        .split_once("object-")?
        .1
        .split_once(".lua")?
        .0
        .parse::<usize>()
        .ok()?
        .checked_sub(1)
}

pub fn check(level: &Level) -> String {
    if level.script.trim().is_empty() && level.objects.iter().all(|o| o.script.trim().is_empty()) {
        return "No script".into();
    }
    if let Some(mut game) = Play::start(level) {
        game.phase = crate::screens::Phase::Hud;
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
        let log = Arc::new(Mutex::new(VecDeque::new()));
        let mut kinds = HashMap::new();
        for kind in PALETTE {
            kinds.insert(kind.label().to_string(), kind);
            kinds.insert(format!("{kind:?}"), kind);
        }
        for (i, a) in level.assets.iter().enumerate() {
            kinds.entry(a.name.clone()).or_insert(Kind::Imported(i));
        }
        let allowed = lua.create_table()?;
        for key in kinds.keys() {
            allowed.set(key.as_str(), true)?;
        }
        let clips = lua.create_table()?;
        for name in level.sound.names() {
            clips.set(name, true)?;
        }
        let limit = level.field.limit();
        let (register, begin, objects, values): (Function, Function, Table, Table) = lua
            .load(include_str!("scene.lua"))
            .set_name("@scene.lua")
            .call((
                allowed,
                clips,
                level.player().map(|i| i + 1),
                limit.x,
                limit.y,
            ))?;
        for o in &level.objects {
            let data = lua.create_table()?;
            data.set("name", o.name.as_str())?;
            data.set("kind", o.kind.label())?;
            data.set("x", o.position[0])?;
            data.set("y", o.position[1])?;
            data.set("z", o.position[2])?;
            data.set("extensions", o.extensions)?;
            data.set("hidden", false)?;
            data.set("taken", false)?;
            for (key, n) in ["r", "g", "b"].into_iter().zip(o.settings.tint) {
                data.set(key, n)?;
            }
            register.call::<()>(data)?;
        }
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
                |i| format!("object-{}.lua", i + 1),
            );
            let env = lua.create_table()?;
            for key in [
                "math", "pairs", "ipairs", "type", "tostring", "tonumber", "assert", "error",
            ] {
                env.set(key, lua.globals().get::<mlua::Value>(key)?)?;
            }
            let output = log.clone();
            let origin = name.clone();
            env.set(
                "print",
                lua.create_function(move |_, args: mlua::MultiValue| {
                    let mut line = format!("{origin}  ");
                    for v in args.into_iter().take(12) {
                        if line.len() > 512 {
                            break;
                        }
                        match v {
                            mlua::Value::String(s) => {
                                line.extend(s.to_string_lossy().chars().take(256))
                            }
                            _ => line.extend(v.to_string()?.chars().take(256)),
                        }
                        line.push(' ');
                    }
                    let mut queue = output.lock().unwrap();
                    if queue.len() == 100 {
                        queue.pop_front();
                    }
                    queue.push_back(line);
                    Ok(())
                })?,
            )?;
            lua.load(source)
                .set_name(format!("@{name}"))
                .set_mode(ChunkMode::Text)
                .set_environment(env.clone())
                .exec()
                .map_err(|e| e.context(format!("Loading {name}")))?;
            let update = env
                .get::<Function>("update")
                .map_err(|_| Error::runtime(format!("{name}: Define function update(dt, game)")))?;
            updates.push((id, update));
        }
        Ok(Some(Self {
            lua,
            updates,
            objects,
            values,
            begin,
            kinds,
            log,
        }))
    }

    pub fn mark_taken(&self, i: usize) -> Result<()> {
        self.values.raw_get::<Table>(i + 1)?.raw_set("taken", true)
    }

    pub fn mark_hidden(&self, i: usize) -> Result<()> {
        self.values.raw_get::<Table>(i + 1)?.raw_set("hidden", true)
    }

    pub fn drain_log(&self, out: &mut VecDeque<String>) {
        out.extend(self.log.lock().unwrap().drain(..));
        out.drain(..out.len().saturating_sub(100));
    }

    pub fn tick(&self, level: &mut Level, play: &mut Play, input: Input) -> Result<f32> {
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
        game.set("button", play.button.take())?;
        game.set("score", play.score)?;
        game.set("total", play.total)?;
        let progress = self.lua.create_table()?;
        for (key, value) in &play.progress {
            match value {
                Value::Flag(v) => progress.raw_set(key.as_str(), *v)?,
                Value::Integer(v) => progress.raw_set(key.as_str(), *v)?,
                Value::Number(v) => progress.raw_set(key.as_str(), *v)?,
                Value::Text(v) => progress.raw_set(key.as_str(), v.as_str())?,
            }
        }
        game.set("progress", progress)?;
        game.set("surface", format!("{:?}", play.surface(level, play.pos)))?;
        let hide = self.lua.create_table()?;
        game.set("hidden", hide.clone())?;
        let (changes, created, sounds, public, travel): (Table, Table, Table, Table, Table) =
            self.begin.call(game.clone())?;
        budget(&self.lua)?;
        for (id, update) in &self.updates {
            let result = if let Some(i) = *id {
                let this = self.objects.raw_get::<Table>(i + 1)?;
                update.call::<()>((input.dt, public.clone(), this))
            } else {
                update.call::<()>((input.dt, public.clone()))
            };
            result.map_err(|e| {
                e.context(match id {
                    Some(i) => {
                        format!("Updating object-{}.lua · {}", i + 1, level.objects[*i].name)
                    }
                    None => "Updating level.lua".into(),
                })
            })?;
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
        // Validate the entire frame before changing the Rust scene.
        let finish = game.raw_get::<Option<bool>>("finish")?.unwrap_or(false);
        let request = match travel.raw_get::<Option<String>>("action")?.as_deref() {
            Some("go") => Some(Travel::Go(travel.raw_get("destination")?)),
            Some("checkpoint") => Some(Travel::Checkpoint),
            Some("respawn") => Some(Travel::Respawn),
            _ => None,
        };
        let mut progress = Values::new();
        for pair in game
            .raw_get::<Table>("progress")?
            .pairs::<mlua::Value, mlua::Value>()
        {
            let (key, value) = pair?;
            let mlua::Value::String(key) = key else {
                return Err(Error::runtime("game.progress needs string keys"));
            };
            if key.as_bytes().len() > 64 {
                return Err(Error::runtime("game.progress keys must fit in 64 bytes"));
            }
            let value = match value {
                mlua::Value::Boolean(v) => Value::Flag(v),
                mlua::Value::Integer(v) => Value::Integer(v),
                mlua::Value::Number(v) => Value::Number(v),
                mlua::Value::String(v) if v.as_bytes().len() <= 1024 => {
                    Value::Text(v.to_str()?.to_owned())
                }
                mlua::Value::String(_) => {
                    return Err(Error::runtime(
                        "game.progress strings must fit in 1024 bytes",
                    ));
                }
                _ => {
                    return Err(Error::runtime(
                        "Use booleans, numbers or text in game.progress",
                    ));
                }
            };
            progress.insert(key.to_str()?.to_owned(), value);
            if progress.len() > 128 {
                return Err(Error::runtime("Too many game.progress entries"));
            }
        }
        crate::progress::validate(&progress).map_err(Error::runtime)?;
        let mut additions = Vec::new();
        for data in created.sequence_values::<Table>() {
            let data = data?;
            let kind = data.raw_get::<String>("kind")?;
            let kind = *self
                .kinds
                .get(&kind)
                .ok_or_else(|| Error::runtime("Unknown object kind"))?;
            let mut obj = Object::new(kind, Vec2::ZERO);
            obj.name = data.raw_get("name")?;
            if obj.role == Role::Player {
                obj.role = Role::Scenery;
            }
            additions.push(obj);
        }
        let mut edits = Vec::new();
        for entry in changes.pairs::<usize, Table>() {
            let (id, t) = entry?;
            let position = [t.raw_get("x")?, t.raw_get("y")?, t.raw_get("z")?];
            let channel = |key| t.raw_get::<f32>(key).map(|v| v.round() as u8);
            edits.push((
                id - 1,
                position,
                [channel("r")?, channel("g")?, channel("b")?],
            ));
        }
        let mut visibility = Vec::new();
        for entry in hide.pairs::<usize, bool>() {
            let (id, hidden) = entry?;
            if id == 0 || id > play.hidden.len() + additions.len() {
                return Err(Error::runtime("Unknown object id in game.hidden"));
            }
            if id - 1 != play.player {
                self.values
                    .raw_get::<Table>(id)?
                    .raw_set("hidden", hidden)?;
                visibility.push((id - 1, hidden));
            }
        }
        let mut audio = Vec::new();
        for item in sounds.sequence_values::<Table>() {
            let t = item?;
            let name = t.raw_get::<String>(1)?;
            let mode = t.raw_get::<String>(2)?;
            audio.push(if mode == "stop" {
                Request::Stop(name)
            } else {
                Request::Play(name, mode == "loop")
            });
        }
        play.progress = progress;
        play.travel = request;
        play.sounds.extend(audio);
        play.apply_scene(level, additions, edits, visibility);
        if finish {
            play.finish(level);
        }
        play.pos = pos;
        play.lift = lift;
        play.message = message.chars().take(160).collect();
        Ok(speed)
    }
}
