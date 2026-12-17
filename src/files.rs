use crate::{
    editor::Editor,
    import::{self, Decoded},
    level::*,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use bevy::{
    prelude::*,
    window::{FileDragAndDrop, WindowCloseRequested},
};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread,
};

/// The starting places offered on the start screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Starter {
    /// A quiet meadow with only the Traveler.
    Meadow,
    /// Cedar Camp, with a cabin, a tent and a campfire.
    Camp,
    /// Willow Creek, with four sparks to collect.
    Sparks,
}

impl Starter {
    pub fn level(self) -> Level {
        match self {
            Self::Meadow => {
                let mut level = Level {
                    name: "My meadow".into(),
                    terrain: Terrain::Meadow,
                    ..Level::empty()
                };
                level
                    .objects
                    .push(Object::new(Kind::Traveler, vec2(0., 1.)).into());
                level
            }
            Self::Camp => serde_json::from_slice(include_bytes!("../levels/cedar-camp.mini.json"))
                .expect("Cedar Camp is a valid level"),
            Self::Sparks => Level::demo(),
        }
    }
}

#[derive(Debug)]
pub enum Action {
    Demo,
    Starter(Starter),
    Open(Option<PathBuf>),
    Save(bool),
    FindDraft,
    Recover(PathBuf),
    CopyCode,
    PasteCode,
    Import(Option<PathBuf>),
    Sound(Option<PathBuf>),
    Exit,
}
impl Action {
    pub fn replaces_level(&self) -> bool {
        matches!(
            self,
            Self::Demo
                | Self::Starter(_)
                | Self::Open(_)
                | Self::PasteCode
                | Self::Recover(_)
                | Self::Exit
        )
    }
}
enum Response {
    Opened(PathBuf, Level, Vec<Decoded>),
    Saved(PathBuf, Level),
    Imported(AssetFile, Decoded),
    Clip(String, Arc<str>),
    Cancelled,
    Code(String),
    Shared(Level, Vec<Decoded>),
    Recovered(Level, Vec<Decoded>),
}
type Job = Result<Response, String>;
const LEVEL_LIMIT: u64 = 64 * 1024 * 1024;
const PREFIX: &str = "MINI1:";
const CODE_LIMIT: usize = 1024 * 1024;

fn encode_code(level: &Level) -> Result<String, String> {
    level.validate()?;
    let data = serde_json::to_vec(level).map_err(|e| e.to_string())?;
    if data.len() as u64 > LEVEL_LIMIT {
        return Err("Level exceeds 64 MiB".into());
    }
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(&data).map_err(|e| e.to_string())?;
    let bytes = encoder.finish().map_err(|e| e.to_string())?;
    if PREFIX.len() + bytes.len().div_ceil(3) * 4 > CODE_LIMIT {
        return Err("Code too large. Share the saved .mini.json file instead.".into());
    }
    Ok(format!("{PREFIX}{}", STANDARD.encode(bytes)))
}

fn decode_code(text: &str) -> Job {
    let code = text.trim();
    if code.len() > CODE_LIMIT {
        return Err("Level code exceeds 1 MiB".into());
    }
    let payload = code
        .strip_prefix(PREFIX)
        .ok_or("Copy a MINI1 level code first")?;
    let bytes = STANDARD.decode(payload).map_err(|_| "Invalid level code")?;
    let mut decoder = flate2::bufread::GzDecoder::new(bytes.as_slice());
    let mut data = Vec::new();
    decoder
        .by_ref()
        .take(LEVEL_LIMIT + 1)
        .read_to_end(&mut data)
        .map_err(|_| "Damaged or incomplete level code")?;
    if !decoder.into_inner().is_empty() {
        return Err("Unexpected data after level code".into());
    }
    let (level, decoded) = decode_level(&data)?;
    Ok(Response::Shared(level, decoded))
}
pub(crate) fn read(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let len = path.metadata().map_err(|e| e.to_string())?.len();
    if len > limit {
        return Err(format!("File exceeds {} MiB", limit >> 20));
    }
    std::fs::read(path).map_err(|e| e.to_string())
}
fn extension(path: &Path) -> String {
    path.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}
pub(crate) fn save(path: &Path, level: &Level) -> Result<(), String> {
    level.validate()?;
    let data = serde_json::to_vec_pretty(level).map_err(|e| e.to_string())?;
    if data.len() as u64 > LEVEL_LIMIT {
        return Err("Level exceeds 64 MiB".into());
    }
    atomic_write(path, &data)
}

pub(crate) fn atomic_write(path: &Path, data: &[u8]) -> Result<(), String> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))
        .map_err(|e| e.to_string())?;
    tmp.write_all(data)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    tmp.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}
fn open(path: PathBuf) -> Job {
    let (level, decoded) = decode_level(&read(&path, LEVEL_LIMIT)?)?;
    Ok(Response::Opened(path, level, decoded))
}

fn decode_level(data: &[u8]) -> Result<(Level, Vec<Decoded>), String> {
    if data.len() as u64 > LEVEL_LIMIT {
        return Err("Level exceeds 64 MiB".into());
    }
    let level: Level = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    level.validate()?;
    let mut decoded = vec![];
    for asset in &level.assets {
        let bytes = STANDARD
            .decode(asset.data.as_bytes())
            .map_err(|e| e.to_string())?;
        decoded.push(import::decode(&asset.format, &bytes)?);
    }
    Ok((level, decoded))
}
fn attach(level: &mut Level, decoded: Vec<Decoded>, meshes: &mut Assets<Mesh>) {
    for (file, d) in level.assets.iter_mut().zip(decoded) {
        let file = Arc::get_mut(file).unwrap();
        file.mesh = meshes.add(d.mesh);
        file.bounds = d.bounds;
    }
}

pub fn load(path: PathBuf, meshes: &mut Assets<Mesh>, standalone: bool) -> Result<Editor, String> {
    let data = read(&path, LEVEL_LIMIT)?;
    launch(&data, meshes, Some(path), standalone)
}

pub fn load_embedded(data: &[u8], meshes: &mut Assets<Mesh>) -> Result<Editor, String> {
    launch(data, meshes, None, true)
}

pub(crate) fn area(path: &Path, meshes: &mut Assets<Mesh>) -> Result<(Level, u64), String> {
    let data = read(path, LEVEL_LIMIT)?;
    let (mut level, decoded) = decode_level(&data)?;
    attach(&mut level, decoded, meshes);
    Ok((level, crate::progress::fingerprint(&data)))
}

fn launch(
    data: &[u8],
    meshes: &mut Assets<Mesh>,
    path: Option<PathBuf>,
    standalone: bool,
) -> Result<Editor, String> {
    let (mut level, decoded) = decode_level(data)?;
    attach(&mut level, decoded, meshes);
    let mut ed = Editor::new(level, path);
    if standalone {
        ed.toggle_play();
        if ed.play.is_none() {
            return Err("This level needs a visible Player to play.".into());
        }
        ed.standalone = true;
        ed.session.entry_version = crate::progress::fingerprint(data);
    }
    Ok(ed)
}

fn run(action: Action, level: Level, path: Option<PathBuf>) -> Job {
    let dialog = || rfd::FileDialog::new().add_filter("bloop level", &["json"]);
    match action {
        Action::CopyCode => return encode_code(&level).map(Response::Code),
        Action::Recover(path) => {
            let (level, decoded) = decode_level(&read(&path, LEVEL_LIMIT)?)?;
            return Ok(Response::Recovered(level, decoded));
        }
        Action::Open(path) => {
            if let Some(path) = path.or_else(|| dialog().pick_file()) {
                return open(path);
            }
        }
        Action::Save(save_as) => {
            let target = path
                .filter(|_| !save_as)
                .or_else(|| dialog().set_file_name("level.mini.json").save_file());
            if let Some(path) = target {
                save(&path, &level)?;
                return Ok(Response::Saved(path, level));
            }
        }
        Action::Sound(path) => {
            if level.sound.clips.len() >= 32 {
                return Err("Sound library is full".into());
            }
            if let Some(path) = path.or_else(|| {
                rfd::FileDialog::new()
                    .add_filter("16-bit PCM audio", &["wav"])
                    .pick_file()
            }) {
                let name = path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .trim()
                    .to_owned();
                if name.is_empty() || name.len() > 128 || level.sound.names().any(|n| n == name) {
                    return Err("Choose a WAV with a unique filename up to 128 bytes".into());
                }
                let bytes = read(&path, crate::sound::MAX_BYTES as u64)?;
                crate::sound::wav(&bytes)?;
                let data = STANDARD.encode(bytes);
                if level.sound.clips.values().map(|a| a.len()).sum::<usize>()
                    + level.assets.iter().map(|a| a.data.len()).sum::<usize>()
                    + data.len()
                    > 60 * 1024 * 1024
                {
                    return Err("Level asset budget is 60 MiB encoded".into());
                }
                return Ok(Response::Clip(name, data.into()));
            }
        }
        Action::Import(path) => {
            if level.assets.len() >= 256 {
                return Err("Asset library is full".into());
            }
            let pick = || {
                rfd::FileDialog::new()
                    .add_filter("Meshes and sprites", &["obj", "glb", "png"])
                    .pick_file()
            };
            if let Some(path) = path.or_else(pick) {
                let bytes = read(&path, import::MAX_BYTES as u64)?;
                let format = extension(&path);
                let name = path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let data = STANDARD.encode(&bytes);
                if level.assets.iter().map(|a| a.data.len()).sum::<usize>()
                    + level.sound.clips.values().map(|a| a.len()).sum::<usize>()
                    + data.len()
                    > 60 * 1024 * 1024
                {
                    return Err("Level asset budget is 60 MiB encoded".into());
                }
                let decoded = import::decode(&format, &bytes)?;
                let file = AssetFile {
                    name,
                    format,
                    data: data.into(),
                    mesh: default(),
                    bounds: decoded.bounds,
                };
                return Ok(Response::Imported(file, decoded));
            }
        }
        _ => unreachable!(),
    }
    Ok(Response::Cancelled)
}

#[derive(Default)]
pub struct Worker(Option<std::sync::Mutex<mpsc::Receiver<Job>>>);

pub fn files(
    mut editor: ResMut<Editor>,
    mut worker: Local<Worker>,
    mut clipboard: ResMut<bevy_egui::EguiClipboard>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drops: MessageReader<FileDragAndDrop>,
    (mut close, mut exit): (MessageReader<WindowCloseRequested>, MessageWriter<AppExit>),
    mut recovery: ResMut<crate::recovery::Recovery>,
) {
    let ed = &mut *editor;
    if close.read().next().is_some() {
        ed.action(Action::Exit);
    }
    for drop in drops.read() {
        if let FileDragAndDrop::DroppedFile { path_buf, .. } = drop
            && !ed.standalone
            && ed.play.is_none()
            && ed.request.is_none()
        {
            ed.action(if extension(path_buf) == "json" {
                Action::Open(Some(path_buf.clone()))
            } else if extension(path_buf) == "wav" {
                Action::Sound(Some(path_buf.clone()))
            } else {
                Action::Import(Some(path_buf.clone()))
            });
        }
    }
    if let Some(rx) = &worker.0 {
        let result = rx.lock().unwrap().try_recv();
        if matches!(result, Err(mpsc::TryRecvError::Empty)) {
            return;
        }
        worker.0 = None;
        ed.busy = false;
        match result.unwrap_or_else(|_| Err("File operation failed".into())) {
            Ok(Response::Clip(name, data)) => {
                ed.status = format!("Imported {name}");
                ed.level.sound.clips.insert(name, data);
                ed.audio_open = true;
            }
            Ok(Response::Imported(mut asset, decoded)) => {
                asset.mesh = meshes.add(decoded.mesh);
                let i = ed.level.assets.len();
                ed.level.assets.push(Arc::new(asset));
                ed.add(Kind::Imported(i));
                ed.shelf = crate::editor::Shelf::Imported;
            }
            Ok(Response::Opened(path, mut level, decoded)) => {
                attach(&mut level, decoded, &mut meshes);
                recovery.clear();
                *ed = Editor::new(level, Some(path));
                ed.status = "Level opened".into();
            }
            Ok(Response::Saved(path, level)) => {
                ed.saved(path, level);
                if !ed.dirty() {
                    recovery.clear();
                }
                ed.status = "Level saved".into();
                ed.saved_at = Some(ed.elapsed);
            }
            Ok(Response::Code(code)) => {
                clipboard.set_text(&code);
                ed.status = if clipboard.get_text().as_deref() == Some(&code) {
                    format!("Level code copied ({} characters)", code.len())
                } else {
                    ed.problem =
                        Some("Clipboard unavailable\nCould not copy the level code.".into());
                    "Could not copy level code".into()
                };
            }
            Ok(Response::Shared(mut level, decoded)) => {
                attach(&mut level, decoded, &mut meshes);
                recovery.clear();
                *ed = Editor::from_code(level);
                ed.status = "Shared level opened. Save to keep a copy.".into();
            }
            Ok(Response::Recovered(mut level, decoded)) => {
                attach(&mut level, decoded, &mut meshes);
                recovery.adopt();
                *ed = Editor::from_code(level);
                ed.status = "Draft recovered. Save to choose a level file.".into();
            }
            Ok(Response::Cancelled) => ed.status = "Ready".into(),
            Err(e) => {
                ed.status = format!("Error · {e}");
                ed.problem = Some(e);
            }
        }
    }
    let Some(action) = ed.request.take() else {
        return;
    };
    match action {
        Action::Exit => {
            recovery.clear();
            exit.write(AppExit::Success);
        }
        Action::Demo | Action::Starter(_) => {
            recovery.clear();
            *ed = match action {
                Action::Starter(starter) => Editor::new(starter.level(), None),
                _ => Editor::default(),
            };
        }
        Action::FindDraft => {
            recovery.find();
            if !recovery.prompting {
                ed.problem = Some(
                    "No draft to recover\nNo unsaved drafts from previous sessions were found."
                        .into(),
                );
            }
        }
        _ => {
            let (tx, rx) = mpsc::channel();
            let level = ed.design().clone();
            let path = ed.path.clone();
            ed.busy = true;
            ed.status = "Working…".into();
            worker.0 = Some(std::sync::Mutex::new(rx));
            let paste = matches!(action, Action::PasteCode).then(|| clipboard.get_text());
            thread::spawn(move || {
                let heading = match &action {
                    Action::Open(_) => "Could not open level",
                    Action::Recover(_) => "Could not recover draft",
                    Action::Save(_) => "Could not save level",
                    Action::Sound(_) => "Could not import sound",
                    Action::Import(_) => "Could not import asset",
                    Action::CopyCode => "Could not create level code",
                    Action::PasteCode => "Could not read level code",
                    _ => "File operation failed",
                };
                let result = match paste {
                    Some(Some(text)) => decode_code(&text),
                    Some(None) => Err("No clipboard text available".into()),
                    None => run(action, level, path),
                };
                let _ = tx.send(result.map_err(|e| format!("{heading}\n{e}")));
            });
        }
    }
}

#[test]
fn starters_are_valid_and_playable() {
    for starter in [Starter::Meadow, Starter::Camp, Starter::Sparks] {
        let level = starter.level();
        level.validate().unwrap();
        assert!(level.player().is_some(), "{starter:?}");
        assert!(Play::start(&level).is_some(), "{starter:?}");
    }
    assert_eq!(Starter::Camp.level().name, "Cedar Camp");
    assert_eq!(Starter::Meadow.level().terrain, Terrain::Meadow);
}

#[test]
fn portable_level_roundtrip_and_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let obj = dir.path().join("triangle.obj");
    std::fs::write(&obj, "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n").unwrap();
    let mut level = Level::demo();
    let Response::Imported(asset, _) =
        run(Action::Import(Some(obj.clone())), level.clone(), None).unwrap()
    else {
        panic!()
    };
    level.assets.push(Arc::new(asset));
    level
        .objects
        .push(Object::new(Kind::Imported(0), Vec2::ZERO).into());
    let path = dir.path().join("level.json");
    save(&path, &level).unwrap();
    std::fs::remove_file(obj).unwrap();
    level.light = Light::Sunset;
    save(&path, &level).unwrap();
    let ed = load(path.clone(), &mut Assets::default(), true).unwrap();
    assert!(ed.standalone && ed.play.is_some());
    assert_eq!(ed.level.light, Light::Sunset);
    assert_eq!(ed.level.assets[0].bounds, vec3(1., 2., 0.04));
    assert_eq!(ed.level.objects, level.objects);
    let code = encode_code(&level).unwrap();
    let Response::Shared(shared, decoded) = decode_code(&code).unwrap() else {
        panic!()
    };
    assert_eq!(decoded.len(), 1);
    let mut copy = Editor::from_code(shared);
    assert!(copy.path.is_none() && copy.dirty());
    assert_eq!(copy.level.objects, level.objects);
    copy.action(Action::PasteCode);
    assert!(copy.confirm.is_some());
    assert!(decode_code(&code[..code.len() - 4]).is_err());
    assert!(decode_code("MINI2:abc").is_err());
    level.version = 0;
    assert!(encode_code(&level).is_err());
    assert!(save(&path, &level).is_err());
    assert!(open(path).is_ok());
}
