use super::*;
use crate::progress::Values;

// Only store changes to authored objects. Scripts recreate transient objects on
// their first update, so their IDs may differ after restarting the Lua VM.
#[derive(Serialize, Deserialize)]
struct Change {
    id: usize,
    position: [f32; 3],
    tint: [u8; 3],
    open: bool,
    hidden: bool,
    taken: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Checkpoint {
    position: [f32; 2],
    yaw: f32,
    lift: f32,
    offset: f32,
    support: Option<usize>,
    start: bool,
    completed: bool,
    changes: Vec<Change>,
    progress: Values,
}

impl Play {
    pub fn checkpoint(&self, source: &Level) -> Checkpoint {
        let scene = self.scene.as_ref().unwrap_or(source);
        let mut changes = vec![];
        for (id, original) in source.objects.iter().enumerate() {
            let o = &scene.objects[id];
            let taken = self.picked_at[id].is_some();
            if taken
                || self.hidden[id]
                || o.position != original.position
                || o.settings.tint != original.settings.tint
                || o.build.open != original.build.open
            {
                changes.push(Change {
                    id,
                    position: o.position,
                    tint: o.settings.tint,
                    open: o.build.open,
                    hidden: self.hidden[id],
                    taken,
                });
            }
        }
        Checkpoint {
            position: self.pos.to_array(),
            yaw: self.yaw,
            lift: self.lift,
            offset: self.offset,
            support: self.support.filter(|i| *i < source.objects.len()),
            start: self.phase == Phase::Start,
            completed: self.completed_at.is_some(),
            changes,
            progress: self.progress.clone(),
        }
    }
}

impl Checkpoint {
    pub fn restore(&self, source: &Level) -> Result<Play, String> {
        crate::progress::validate(&self.progress)?;
        let pos = Vec2::from_array(self.position);
        if !pos.is_finite()
            || pos.abs().cmpgt(source.field.limit()).any()
            || !(-3.0..=10.).contains(&self.lift)
            || !(-1000.0..=1000.).contains(&self.offset)
            || self.yaw.abs() > std::f32::consts::TAU
            || self.changes.len() > source.objects.len()
        {
            return Err("Invalid checkpoint".into());
        }
        let mut scene = source.clone();
        let mut last = None;
        for change in &self.changes {
            let i = change.id;
            let o = scene
                .objects
                .get_mut(i)
                .ok_or("Unknown checkpoint object")?;
            if last.is_some_and(|prev| prev >= i)
                || (change.taken && (o.role != Role::Pickup || !o.visible))
                || (change.hidden && o.role == Role::Player)
            {
                return Err("Invalid checkpoint object".into());
            }
            last = Some(i);
            o.position = change.position;
            o.settings.tint = change.tint;
            o.build.open = change.open;
        }
        scene.validate()?;
        let mut game = Play::start(&scene).ok_or("Missing player")?;
        for change in &self.changes {
            let i = change.id;
            if change.taken {
                game.picked_at[i] = Some(-1.);
                game.score += 1;
                if let Some(script) = &game.script {
                    script.mark_taken(i).map_err(|e| e.to_string())?;
                }
            }
            if change.hidden {
                game.hidden[i] = true;
                if let Some(script) = &game.script {
                    script.mark_hidden(i).map_err(|e| e.to_string())?;
                }
            }
        }
        game.falls = Falls::active(&scene, Some(&game.hidden)).collect();
        game.field = Field::with_falls(&scene, &game.falls);
        game.pos = pos;
        game.yaw = self.yaw;
        game.lift = self.lift;
        game.offset = self.offset;
        game.resettle(&scene);
        if let Some(id) = self.support {
            let o = scene.objects.get(id).ok_or("Unknown checkpoint surface")?;
            let height = o.deck(pos).ok_or("Missing checkpoint surface")?;
            game.support = Some(id);
            game.floor = game.ground(o.pos()) + height;
        }
        if !self.start && game.phase == Phase::Start {
            game.begin(&scene);
        }
        if self.completed {
            game.completed_at = Some(-1.);
            if scene.screens.0[Phase::End as usize].enabled {
                game.phase = Phase::End;
            }
        }
        game.progress = self.progress.clone();
        if !self.changes.is_empty() || game.script.is_some() {
            game.scene = Some(scene);
        }
        Ok(game)
    }
}
