use crate::{files::Action, level::*, script, terrain::Brush};
use bevy::prelude::*;
use std::{collections::BTreeSet, path::PathBuf};

#[derive(Default)]
pub struct Selection {
    pub ids: BTreeSet<usize>,
    anchor: Option<usize>,
}
impl Selection {
    pub fn only(&self) -> Option<usize> {
        (self.ids.len() == 1).then(|| *self.ids.first().unwrap())
    }
    pub fn set(&mut self, id: Option<usize>) {
        self.ids.clear();
        self.ids.extend(id);
        self.anchor = id;
    }
    pub fn click(&mut self, i: usize, ctrl: bool, shift: bool, filtered: Option<&[usize]>) {
        if shift && let Some(anchor) = self.anchor {
            if !ctrl {
                self.ids.clear();
            }
            let range = anchor.min(i)..=anchor.max(i);
            if let Some(rows) = filtered {
                if rows.contains(&anchor) {
                    self.ids
                        .extend(rows.iter().copied().filter(|n| range.contains(n)));
                    return;
                }
            } else {
                self.ids.extend(range);
                return;
            }
        }
        if ctrl {
            if !self.ids.insert(i) {
                self.ids.remove(&i);
            }
            self.anchor = Some(i);
        } else {
            self.set(Some(i));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shelf {
    BuiltIn,
    Trees,
    Plants,
    Rocks,
    Build,
    Village,
    Landmarks,
    Imported,
}

/// A one-click repair offered with a problem.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fix {
    /// Add the Traveler near the middle of the view.
    AddTraveler,
    /// Show this hidden player.
    Show(usize),
}

#[derive(Resource)]
pub struct Editor {
    pub standalone: bool,
    pub level: Level,
    pub path: Option<PathBuf>,
    pub selected: Selection,
    pub gizmo_hover: Option<crate::gizmo::Grip>,
    pub brush: Option<Brush>,
    pub terrain_size: [u16; 2],
    pub radius: f32,
    pub strength: f32,
    pub designer: crate::screens::Designer,
    pub audio_open: bool,
    pub preview: Vec<crate::sound::Request>,
    pub problem: Option<String>,
    pub debug: bool,
    pub paused: bool,
    pub step: bool,
    pub scripting: bool,
    pub object_script: bool,
    pub diagnostic: Option<String>,
    pub focus: Vec2,
    pub zoom: f32,
    pub snap: bool,
    pub grid: bool,
    pub pixel_size: u32,
    pub viewport: UVec2,
    pub play: Option<Play>,
    pub session: crate::progress::Session,
    pub status: String,
    pub fps: f32,
    pub elapsed: f32,
    pub request: Option<Action>,
    pub confirm: Option<Action>,
    pub busy: bool,
    pub search: String,
    /// Asks Properties to show and focus the selected object's name.
    pub rename: bool,
    pub shelf: Shelf,
    /// The repair offered with the current problem.
    pub fix: Option<Fix>,
    /// Editor sound effects waiting to play.
    pub sounds: Vec<crate::sound::Cue>,
    /// Objects added in the last moment, with the time they arrived, so they can pop in.
    pub arrivals: Vec<(usize, f32)>,
    /// When the level was last saved, for the sparkle.
    pub saved_at: Option<f32>,
    /// Mirrors the reduced motion preference for the scene.
    pub calm: bool,
    /// Mirrors the sound effects preference.
    pub sound_effects: bool,
    saved: Option<Level>,
    undo: Vec<Level>,
    redo: Vec<Level>,
}
impl Default for Editor {
    fn default() -> Self {
        Self::new(Level::demo(), None)
    }
}
impl Editor {
    pub fn new(level: Level, path: Option<PathBuf>) -> Self {
        Self {
            standalone: false,
            gizmo_hover: None,
            selected: Selection {
                ids: level.player().into_iter().collect(),
                anchor: level.player(),
            },
            brush: None,
            terrain_size: level.field.size(),
            radius: 0.85,
            strength: 0.35,
            designer: Default::default(),
            audio_open: false,
            preview: vec![],
            problem: None,
            debug: false,
            paused: false,
            step: false,
            scripting: false,
            object_script: false,
            diagnostic: None,
            saved: Some(level.clone()),
            undo: vec![level.clone()],
            redo: vec![],
            level,
            path,
            focus: vec2(0., -0.98),
            zoom: 1.,
            snap: false,
            grid: false,
            pixel_size: 2,
            viewport: uvec2(900, 600),
            play: None,
            session: default(),
            status: "Ready".into(),
            fps: 0.,
            elapsed: 0.,
            request: None,
            confirm: None,
            busy: false,
            search: String::new(),
            rename: false,
            shelf: Shelf::BuiltIn,
            fix: None,
            sounds: vec![],
            arrivals: vec![],
            saved_at: None,
            calm: false,
            sound_effects: true,
        }
    }
    pub fn dirty(&self) -> bool {
        self.saved.as_ref() != Some(self.design())
    }
    pub fn design(&self) -> &Level {
        self.session.original.as_ref().unwrap_or(&self.level)
    }
    pub fn saved(&mut self, path: PathBuf, level: Level) {
        self.path = Some(path);
        self.saved = Some(level);
    }
    pub fn from_code(level: Level) -> Self {
        let mut editor = Self::new(level, None);
        editor.saved = None;
        editor
    }
    pub fn record(&mut self) {
        if self.undo.last() != Some(&self.level) {
            if self.undo.len() >= 64 {
                self.undo.remove(0);
            }
            self.undo.push(self.level.clone());
            self.redo.clear();
        }
    }
    pub fn can_undo(&self) -> bool {
        self.undo.len() > 1
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn history(&mut self, redo: bool) {
        self.record();
        if redo {
            if let Some(next) = self.redo.pop() {
                self.undo.push(next);
            }
        } else if self.can_undo() {
            self.redo.push(self.undo.pop().unwrap());
        }
        let next = self.undo.last().unwrap();
        if self.level.objects.len() != next.objects.len() {
            self.selected.set(None);
        }
        self.level = next.clone();
        self.terrain_size = self.level.field.size();
        let limit = self.level.field.limit();
        self.focus = self.focus.clamp(-limit, limit);
        self.diagnostic = None;
    }
    pub fn action(&mut self, action: Action) {
        if self.busy || self.confirm.is_some() {
            return;
        }
        if action.replaces_level() && self.dirty() {
            self.confirm = Some(action);
        } else {
            self.request = Some(action);
        }
    }
    pub fn resize_terrain(&mut self) {
        let Some(field) = self.level.field.resized(self.terrain_size) else {
            return;
        };
        let limit = field.limit();
        if let Some(obj) = self
            .level
            .objects
            .iter()
            .find(|o| o.pos().abs().cmpgt(limit).any())
        {
            self.status = format!("Error · Move {} inside the new bounds first", obj.name);
            self.problem = Some(format!(
                "Terrain resize blocked\nMove {} inside the new bounds first.",
                obj.name
            ));
            return;
        }
        self.record();
        self.level.field = field.into();
        self.focus = self.focus.clamp(-limit, limit);
        self.status = format!(
            "Terrain resized to {} × {}",
            self.terrain_size[0], self.terrain_size[1]
        );
        self.record();
    }
    pub fn add(&mut self, kind: Kind) {
        let limit = self.level.field.limit();
        let at = if self.snap {
            (self.focus * 2.).round() * 0.5
        } else {
            self.focus
        };
        let mut object = Object::new(kind, at.clamp(-limit, limit));
        if let Kind::Imported(i) = kind {
            object.name = self.level.assets[i].name.clone();
        }
        self.insert(object);
    }
    pub fn make_player(&mut self, idx: usize) {
        for (i, obj) in self.level.objects.iter_mut().enumerate() {
            if obj.role == Role::Player && i != idx {
                obj.role = Role::Scenery;
            }
        }
        self.level.objects[idx].role = Role::Player;
    }
    pub fn select_all(&mut self) {
        let query = self.search.to_lowercase();
        self.selected.set(None);
        self.selected.ids.extend(
            self.level
                .objects
                .iter()
                .enumerate()
                .filter(|(_, o)| query.is_empty() || o.name.to_lowercase().contains(&query))
                .map(|(i, _)| i),
        );
        self.selected.anchor = self.selected.ids.first().copied();
        self.brush = None;
    }
    pub fn focus_selection(&mut self) {
        if self.selected.ids.is_empty() {
            return;
        }
        let sum: Vec2 = self
            .selected
            .ids
            .iter()
            .map(|&i| self.level.objects[i].pos())
            .sum();
        self.focus = sum / self.selected.ids.len() as f32;
    }
    pub fn reset_view(&mut self) {
        self.focus = vec2(0., -0.98);
        self.zoom = 1.;
    }
    pub fn edit_object_script(&mut self) {
        self.object_script = true;
        self.scripting = true;
        self.diagnostic = None;
    }
    pub fn snap_target(&self, id: usize, target: Vec2) -> Vec2 {
        let moving = &self.level.objects[id];
        let mut best = (target * 2.).round() * 0.5;
        if moving.kind.building() {
            let mut reach = 0.36_f32.powi(2);
            for (i, other) in self.level.objects.iter().enumerate() {
                if !other.visible
                    || !other.kind.building()
                    || self.selected.ids.contains(&i)
                    || i == id
                {
                    continue;
                }
                for fixed in other.sockets() {
                    for socket in moving.sockets() {
                        let candidate = other.pos() + fixed - socket;
                        let d = candidate.distance_squared(target);
                        if d < reach {
                            best = candidate;
                            reach = d;
                        }
                    }
                }
            }
        }
        best
    }
    pub fn move_selection(&mut self, mut delta: Vec2) {
        let limit = self.level.field.limit();
        for &i in &self.selected.ids {
            let at = self.level.objects[i].pos();
            delta = delta.clamp(-limit - at, limit - at);
        }
        for &i in &self.selected.ids {
            let p = &mut self.level.objects[i].position;
            p[0] = (p[0] + delta.x).clamp(-limit.x, limit.x);
            p[2] = (p[2] + delta.y).clamp(-limit.y, limit.y);
        }
    }
    pub fn split_bays(&mut self, id: usize) {
        let o = &self.level.objects[id];
        if !o.kind.modular() || o.role != Role::Scenery || o.extensions == 0 {
            return;
        }
        if self.level.objects.len() + o.extensions as usize > 10000 {
            self.status = "Level is full".into();
            return;
        }
        let step = Vec2::from_angle(-o.yaw.to_radians()) * o.scale * o.build.width;
        let mut bays = Vec::new();
        for i in 0..=o.extensions {
            let at = o.pos() + step * (i as f32 - o.extensions as f32 * 0.5);
            if at.abs().cmpgt(self.level.field.limit()).any() {
                self.status = "Move the whole run inside the terrain before splitting".into();
                return;
            }
            let mut part = o.clone();
            part.position[0] = at.x;
            part.position[2] = at.y;
            part.extensions = 0;
            if o.kind == Kind::Roof {
                part.build.left &= i == 0;
                part.build.right &= i == o.extensions;
            }
            // Keep the original object's ID, name and script on the first bay.
            if i != 0 {
                part.name = format!("{} {}", o.kind.label(), i + 1);
                part.script.clear();
            }
            bays.push(part);
        }
        self.record();
        self.level.objects[id] = bays.remove(0);
        self.level.objects.extend(bays);
        self.selected.set(Some(id));
        self.status = "Split into individual bays".into();
        self.record();
    }
    pub fn duplicate(&mut self) {
        let start = self.level.objects.len();
        if self.selected.ids.is_empty() {
            return;
        }
        if start + self.selected.ids.len() > 10000 {
            self.status = "Level is full".into();
            return;
        }
        for &i in &self.selected.ids {
            let mut obj = self.level.objects[i].clone();
            if obj.role == Role::Player {
                obj.role = Role::Scenery;
            }
            self.level.objects.push(obj);
        }
        self.selected.ids = (start..self.level.objects.len()).collect();
        self.selected.anchor = Some(start);
        self.arrive(start..self.level.objects.len());
        let left = self
            .selected
            .ids
            .iter()
            .any(|&i| self.level.objects[i].pos().x > self.level.field.limit().x - 1.);
        self.move_selection(if left { -Vec2::X } else { Vec2::X });
        self.record();
    }
    fn insert(&mut self, obj: Object) {
        if self.level.objects.len() >= 10000 {
            self.status = "Level is full".into();
            return;
        }
        self.search.clear();
        self.status = format!("Added {}", obj.name);
        self.selected.set(Some(self.level.objects.len()));
        self.brush = None;
        self.arrive(self.level.objects.len()..self.level.objects.len() + 1);
        let player = obj.role == Role::Player;
        self.level.objects.push(obj);
        if player {
            self.make_player(self.level.objects.len() - 1);
        }
        self.record();
    }
    /// Pops new objects into the scene with a bloop.
    fn arrive(&mut self, objects: std::ops::Range<usize>) {
        let now = self.elapsed;
        self.arrivals.retain(|(i, _)| !objects.contains(i));
        self.arrivals.extend(objects.map(|i| (i, now)));
        self.sounds.push(crate::sound::Cue::Bloop);
    }
    /// How far an object has grown into place, from 0 when added to 1.
    pub fn arrival(&self, index: usize) -> f32 {
        if self.calm || self.play.is_some() {
            return 1.;
        }
        self.arrivals
            .iter()
            .find(|(i, _)| *i == index)
            .map_or(1., |(_, start)| {
                ((self.elapsed - start) / 0.38).clamp(0., 1.)
            })
    }
    /// An open spot near the middle of the view where a character can stand.
    pub fn free_spot(&self) -> Vec2 {
        let limit = self.level.field.limit() - 0.6;
        let open = |p: Vec2| {
            self.level.surface(p) != crate::terrain::Surface::Water
                && self.level.objects.iter().all(|o| {
                    !o.visible || o.pos().distance(p) > o.blocking_range().max(o.radius) + 0.7
                })
        };
        let center = self.focus.clamp(-limit, limit);
        for ring in 0..24 {
            let reach = ring as f32 * 0.5;
            let steps = (ring * 8).max(1);
            for step in 0..steps {
                let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
                let p = (center + Vec2::from_angle(angle) * reach).clamp(-limit, limit);
                if open(p) {
                    return (p * 4.).round() / 4.;
                }
            }
        }
        center
    }
    /// Applies the repair offered with the current problem, then starts Play.
    pub fn apply_fix(&mut self) {
        let Some(fix) = self.fix.take() else {
            return;
        };
        self.problem = None;
        match fix {
            Fix::AddTraveler => {
                let at = self.free_spot();
                self.insert(Object::new(Kind::Traveler, at));
            }
            Fix::Show(i) => {
                let Some(obj) = self.level.objects.get_mut(i) else {
                    return;
                };
                obj.visible = true;
                self.selected.set(Some(i));
                self.record();
            }
        }
        self.toggle_play();
    }
    pub fn delete(&mut self) {
        if !self.selected.ids.is_empty() {
            let mut i = 0;
            self.level.objects.retain(|_| {
                let keep = !self.selected.ids.contains(&i);
                i += 1;
                keep
            });
            self.selected.set(None);
            self.record();
        }
    }
    pub fn restart(&mut self, skip_start: bool) {
        self.paused = false;
        self.step = false;
        self.play = Play::start(&self.level);
        if let Some(game) = &mut self.play {
            game.progress.clone_from(&self.session.entry_values);
        }
        if skip_start
            && let Some(game) = &mut self.play
            && game.phase == crate::screens::Phase::Start
        {
            game.begin(&self.level);
        }
    }
    pub fn toggle_play(&mut self) {
        self.paused = false;
        self.step = false;
        self.preview.clear();
        if let Some(game) = self.play.take() {
            if let Some(original) = std::mem::take(&mut self.session).original {
                self.level = original;
                return;
            }
            if let Some(error) = game.script_error {
                self.object_script = false;
                if let Some(i) =
                    script::error_object(&error).filter(|&i| i < self.level.objects.len())
                {
                    self.selected.set(Some(i));
                    self.object_script = true;
                }
                self.designer.open = false;
                self.diagnostic = Some(format!("Error · {error}"));
                self.scripting = true;
            }
        } else {
            self.record();
            self.diagnostic = None;
            self.play = Play::start(&self.level);
            if self.play.is_none() {
                // Play needs a visible player. A hidden one is the likeliest slip, so offer to show it.
                let hidden = self
                    .level
                    .objects
                    .iter()
                    .position(|o| o.role == Role::Player);
                self.fix = Some(hidden.map_or(Fix::AddTraveler, Fix::Show));
                self.problem = Some(match hidden {
                    Some(i) => {
                        let name = &self.level.objects[i].name;
                        format!("{name} is hidden\nPlay follows your character, and {name} is hidden. Show it to start exploring.")
                    }
                    None => "Who’s exploring?\nPlay needs a character to walk around as. Add the Traveler and you’re ready to go.".into(),
                });
                self.status = "Add a character to play".into();
            }
        }
    }
    pub fn target(&self) -> Vec2 {
        self.play.as_ref().map_or(self.focus, |p| {
            p.pos - vec2(0., 1.4 + p.floor * (0.8 / 0.6))
        })
    }
    pub fn resolution(&self) -> UVec2 {
        let factor = self
            .pixel_size
            .max(self.viewport.x.div_ceil(1024))
            .max(self.viewport.y.div_ceil(720));
        (self.viewport + UVec2::splat(factor - 1)) / factor
    }
    pub fn fit_zoom(&self) -> f32 {
        // Orthographic projection compresses Z by 0.6. Reserve a margin for
        // the outline and raised terrain at the back edge.
        let grid = self.resolution().as_vec2();
        let size = self.level.field.extent() * vec2(2., 1.2) + vec2(2., 3.);
        let visible = vec2(grid.x / grid.y, 1.) * 12.2;
        (visible / size).min_element().clamp(0.1, 1.)
    }
    pub fn density(&self) -> f32 {
        let zoom = if self.play.is_some() {
            self.zoom.max(0.55)
        } else {
            self.zoom
        };
        (self.resolution().y as f32 / 12.2 * zoom).max(1.)
    }
    pub fn snapped_focus(&self) -> Vec2 {
        let scale = vec2(1., 0.6) * self.density();
        (self.target() * scale).round() / scale
    }
}

pub fn simulate(
    mut editor: ResMut<Editor>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut sample: Local<(f32, u32)>,
) {
    use KeyCode::*;
    let ed = &mut *editor;
    ed.elapsed = time.elapsed_secs();
    let now = ed.elapsed;
    ed.arrivals.retain(|(_, start)| now - start < 0.5);
    sample.0 += time.delta_secs();
    sample.1 += 1;
    if sample.0 > 0.4 {
        ed.fps = sample.1 as f32 / sample.0;
        *sample = (0., 0);
    }
    if ed.confirm.is_some() || ed.problem.is_some() || ed.session.confirm_reset {
        return;
    }
    if let Some(play) = &mut ed.play {
        if keyboard.just_pressed(KeyR) {
            if keyboard.any_pressed([ShiftLeft, ShiftRight]) {
                ed.session.confirm_reset = true;
            } else if let Err(e) = ed.respawn() {
                ed.problem = Some(e);
            }
            return;
        }
        if let Some((_, remaining)) = &mut play.notice {
            *remaining -= time.delta_secs();
            if *remaining <= 0. {
                play.notice = None;
            }
        }
        if play.script_error.is_some() && !play.error_dismissed {
            return;
        }
        if ed.paused && !ed.step {
            return;
        }
        let dt = if std::mem::take(&mut ed.step) {
            1. / 60.
        } else {
            time.delta_secs().min(0.08)
        };
        let key = |a, b| f32::from(keyboard.any_pressed([a, b]));
        let dir = vec2(
            key(KeyD, ArrowRight) - key(KeyA, ArrowLeft),
            key(KeyS, ArrowDown) - key(KeyW, ArrowUp),
        );
        play.update(
            &ed.level,
            script::Input {
                dt,
                dir: dir.normalize_or_zero(),
                sprint: keyboard.any_pressed([ShiftLeft, ShiftRight]),
                space: keyboard.pressed(Space),
                interact: keyboard.just_pressed(KeyE),
            },
        );
        if keyboard.just_pressed(F6)
            && play.phase == crate::screens::Phase::Hud
            && (play.script_error.is_none() || play.error_dismissed)
            && play.travel.is_none()
        {
            play.travel = Some(crate::progress::Request::Checkpoint);
        }
    }
}
