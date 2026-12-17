//! Level audio is embedded so shared and standalone levels use the same clips.
use crate::editor::Editor;
use base64::{Engine, engine::general_purpose::STANDARD};
use bevy::prelude::{NonSendMut, ResMut};
use hound::{SampleFormat, WavReader};
use rodio::{OutputStream, OutputStreamHandle, Sink, Source, buffer::SamplesBuffer};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};

pub const BUILTINS: [&str; 4] = ["Chime", "Spark", "Fanfare", "Meadow"];
pub const EVENTS: [&str; 4] = ["Start", "Pickup", "Finish", "Music loop"];
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sound {
    pub volume: u8,
    pub events: [String; 4],
    pub clips: BTreeMap<String, Arc<str>>,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            volume: 65,
            events: Default::default(),
            clips: Default::default(),
        }
    }
}

impl Sound {
    pub fn names(&self) -> impl Iterator<Item = &str> {
        BUILTINS
            .into_iter()
            .chain(self.clips.keys().map(String::as_str))
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.volume > 100 || self.clips.len() > 32 {
            return Err("Invalid audio volume or more than 32 clips".into());
        }
        for (name, data) in &self.clips {
            if name.trim().is_empty()
                || name.len() > 128
                || BUILTINS.contains(&name.as_str())
                || data.len() > MAX_BYTES.div_ceil(3) * 4
            {
                return Err(format!("Invalid or oversized sound {name}"));
            }
            self.samples(name)?;
        }
        for name in &self.events {
            if !name.is_empty() && !self.names().any(|n| n == name) {
                return Err(format!("Missing sound {name}"));
            }
        }
        Ok(())
    }
    fn samples(&self, name: &str) -> Result<SamplesBuffer<f32>, String> {
        if let Some(data) = self.clips.get(name) {
            let bytes = STANDARD
                .decode(data.as_bytes())
                .map_err(|_| format!("Invalid sound data for {name}"))?;
            return wav(&bytes).map_err(|e| format!("{name} · {e}"));
        }
        let notes: &[i32] = match name {
            "Chime" => &[60, 67, 72],
            "Spark" => &[81, 88],
            "Fanfare" => &[60, 64, 67, 72, 76, 79, 84],
            "Meadow" => &[
                48, 55, 64, 67, 52, 59, 64, 71, 45, 52, 60, 67, 41, 48, 57, 60,
            ],
            _ => return Err(format!("Unknown sound {name}")),
        };
        let duration = if name == "Meadow" { 0.5 } else { 0.12 };
        let rate = 22050.;
        let mut samples = Vec::new();
        for note in notes {
            let hz = 440. * 2f32.powf((*note as f32 - 69.) / 12.);
            for i in 0..(duration * rate) as usize {
                let t = i as f32 / rate;
                let phase = std::f32::consts::TAU * hz * t;
                let envelope = (t * 140.).min(1.) * (1. - t / duration).powi(2);
                samples.push(0.25 * envelope * (phase.sin() + 0.22 * (phase * 2.).sin()));
            }
        }
        Ok(SamplesBuffer::new(1, rate as u32, samples))
    }
    pub fn cue(&self, index: usize, queue: &mut Vec<Request>) {
        if !self.events[index].is_empty() {
            queue.push(Request::Play(self.events[index].clone(), index == 3));
        }
    }
}

pub fn wav(bytes: &[u8]) -> Result<SamplesBuffer<f32>, String> {
    if bytes.len() > MAX_BYTES {
        return Err("WAV exceeds 8 MiB".into());
    }
    let mut reader = WavReader::new(bytes).map_err(|e| e.to_string())?;
    let spec = reader.spec();
    if spec.sample_format != SampleFormat::Int
        || spec.bits_per_sample != 16
        || !(1..=2).contains(&spec.channels)
        || !(8000..=96000).contains(&spec.sample_rate)
        || reader.len() == 0
        || reader.len() as usize > bytes.len() / 2
    {
        return Err("Use a nonempty 16-bit PCM WAV, mono or stereo, 8–96 kHz".into());
    }
    let samples = reader
        .samples::<i16>()
        .map(|v| v.map(|n| n as f32 / 32768.))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(SamplesBuffer::new(spec.channels, spec.sample_rate, samples))
}

/// Editor sound effects and footsteps. They follow the sound effects preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// A soft bubble when an object is added.
    Bloop,
    /// A quiet tick while an object is resized, lower for bigger sizes. The number counts size
    /// notches of 6% from the normal size.
    Resize(i8),
    /// One footstep of the player, with a seed so each step sounds a little different.
    Step(Footing, u8),
}

/// What the player is walking on, for the sound of a footstep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Footing {
    Earth,
    Grass,
    Sand,
    Snow,
    Ice,
    /// A deck, bridge or floor.
    Boards,
}

/// The size notch of a scale, so resizing ticks every 6% and not every frame.
pub fn notch(scale: f32) -> i8 {
    (scale.max(0.01).ln() / 0.06f32.ln_1p()).floor() as i8
}

/// A small, repeatable noise generator for the synthesized sounds.
#[derive(Clone)]
struct Noise(u32);

impl Noise {
    fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }
    /// White noise from -1 to 1.
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2. - 1.
    }
}

const EFFECT_RATE: f32 = 22050.;

impl Cue {
    /// How loud the cue plays, before the effects are mixed in.
    fn volume(self) -> f32 {
        match self {
            Self::Bloop => 0.5,
            Self::Resize(_) => 0.22,
            Self::Step(..) => 0.12,
        }
    }
    fn samples(self) -> SamplesBuffer<f32> {
        let rate = EFFECT_RATE;
        let tau = std::f32::consts::TAU;
        let samples: Vec<f32> = match self {
            Self::Bloop => {
                let duration = 0.17;
                let mut phase = 0f32;
                (0..(duration * rate) as usize)
                    .map(|i| {
                        let t = i as f32 / rate;
                        // A quick upward glide, like a bubble rising through water.
                        let hz = 290. + 560. * (1. - (-t * 34.).exp());
                        phase += tau * hz / rate;
                        let envelope = (t * 500.).min(1.) * (-t * 24.).exp();
                        0.3 * envelope * (phase.sin() + 0.12 * (phase * 2.).sin())
                    })
                    .collect()
            }
            Self::Resize(notch) => {
                // Bigger things sound a little deeper.
                let hz = 650. * 2f32.powf(-(notch as f32) / 60.);
                let duration = 0.05;
                (0..(duration * rate) as usize)
                    .map(|i| {
                        let t = i as f32 / rate;
                        let phase = tau * hz * t;
                        let envelope = (t * 900.).min(1.) * (-t * 95.).exp();
                        0.3 * envelope * (phase.sin() + 0.2 * (phase * 2.).sin())
                    })
                    .collect()
            }
            Self::Step(footing, seed) => step(footing, seed),
        };
        SamplesBuffer::new(1, rate as u32, samples)
    }
}

/// A tiny, rounded "pat" for a footstep: a soft tone that dips in pitch, with a hint of what
/// is underfoot. Even seeds are the left foot and odd seeds the right, a little higher.
fn step(footing: Footing, seed: u8) -> Vec<f32> {
    let rate = EFFECT_RATE;
    let tau = std::f32::consts::TAU;
    let mut noise = Noise::new(seed as u32 + 1);
    let foot = if seed.is_multiple_of(2) { 1. } else { 1.12 };
    // Each step is a touch higher or lower, so a walk doesn't sound like a loop.
    let pitch = foot * (0.97 + 0.06 * (noise.next() * 0.5 + 0.5));
    // The tone's pitch, how bright and how much of the texture, and how fast it fades.
    let (hz, bright, texture, decay) = match footing {
        Footing::Earth => (400., 0.1, 0.15, 48.),
        Footing::Grass => (460., 0.18, 0.25, 44.),
        Footing::Sand => (380., 0.14, 0.3, 36.),
        Footing::Snow => (520., 0.3, 0.35, 40.),
        Footing::Ice => (760., 0.5, 0.1, 60.),
        Footing::Boards => (300., 0.08, 0.1, 42.),
    };
    let duration = 0.09;
    let mut phase = 0f32;
    let mut low = 0f32;
    let mut grain = 1f32;
    let mut samples: Vec<f32> = (0..(duration * rate) as usize)
        .map(|i| {
            let t = i as f32 / rate;
            // Starts a little high and settles, which makes it bouncy rather than a thud.
            let glide = 1. + 0.35 * (-t * 70.).exp();
            phase += tau * hz * pitch * glide / rate;
            let tone = phase.sin() + 0.15 * (phase * 2.).sin();
            // Snow crunches softly: its texture comes in tiny grains.
            if footing == Footing::Snow && i % 40 == 0 {
                grain = if noise.next() > -0.3 { 1. } else { 0.2 };
            }
            low += bright * (noise.next() * grain - low);
            let envelope = (t * 600.).min(1.) * (-t * decay).exp();
            envelope * (tone + texture * 4. * low)
        })
        .collect();
    let peak = samples.iter().fold(0f32, |m, x| m.max(x.abs())).max(1e-6);
    for x in &mut samples {
        *x *= 0.3 / peak;
    }
    samples
}

#[derive(Debug, PartialEq)]
pub enum Request {
    Play(String, bool),
    Stop(String),
    Reset,
}

#[derive(Default)]
pub struct Mixer {
    device: Option<(OutputStream, OutputStreamHandle)>,
    voices: Vec<(String, Sink)>,
    playing: bool,
    muted: bool,
    cache: BTreeMap<String, rodio::source::Buffered<SamplesBuffer<f32>>>,
    /// Set when editor sound effects could not play, so they stay quiet instead of retrying.
    effects_failed: bool,
    /// When the last resize tick played, so a fast drag doesn't rattle.
    last_tick: Option<std::time::Instant>,
}

impl Mixer {
    fn effect(&mut self, cue: Cue) -> Result<(), String> {
        if let Cue::Resize(_) = cue {
            let now = std::time::Instant::now();
            if self
                .last_tick
                .is_some_and(|t| now - t < std::time::Duration::from_millis(45))
            {
                return Ok(());
            }
            self.last_tick = Some(now);
        }
        let sink = self.sink()?;
        sink.set_volume(cue.volume());
        sink.append(cue.samples());
        sink.detach();
        Ok(())
    }
    fn sink(&mut self) -> Result<Sink, String> {
        if self.device.is_none() {
            self.device = Some(OutputStream::try_default().map_err(|e| e.to_string())?);
        }
        Sink::try_new(&self.device.as_ref().unwrap().1).map_err(|e| e.to_string())
    }
    fn run(&mut self, bank: &Sound, request: Request) -> Result<(), String> {
        match request {
            Request::Reset => {
                self.voices.clear();
                self.cache.clear();
            }
            Request::Stop(name) => self.voices.retain(|(n, _)| n != &name),
            Request::Play(name, looping) => {
                if self.device.is_none() {
                    self.device = Some(OutputStream::try_default().map_err(|e| e.to_string())?);
                }
                if looping {
                    self.voices.retain(|(n, _)| n != &name);
                }
                if self.voices.len() >= 16 {
                    return Ok(());
                }
                // Reset clears this bank when the player enters another area.
                let samples = if self.playing {
                    if !self.cache.contains_key(&name) {
                        self.cache
                            .insert(name.clone(), bank.samples(&name)?.buffered());
                    }
                    self.cache[&name].clone()
                } else {
                    bank.samples(&name)?.buffered()
                };
                let sink =
                    Sink::try_new(&self.device.as_ref().unwrap().1).map_err(|e| e.to_string())?;
                sink.set_volume(bank.volume as f32 / 100.);
                if looping {
                    sink.append(samples.repeat_infinite());
                } else {
                    sink.append(samples);
                }
                self.voices.push((name, sink));
            }
        }
        Ok(())
    }
}

pub fn output(mut mixer: NonSendMut<Mixer>, mut editor: ResMut<Editor>) {
    let ed = &mut *editor;
    if mixer.playing != ed.play.is_some() {
        mixer.voices.clear();
        mixer.playing = ed.play.is_some();
        mixer.cache.clear();
        mixer.muted = false;
    }
    if !mixer.playing && !ed.audio_open {
        mixer.voices.clear();
    }
    mixer.voices.retain(|(_, s)| !s.empty());
    for (_, sink) in &mixer.voices {
        sink.set_volume(ed.level.sound.volume as f32 / 100.);
        if ed.paused
            || ed
                .play
                .as_ref()
                .is_some_and(|p| p.script_error.is_some() && !p.error_dismissed)
        {
            sink.pause();
        } else {
            sink.play();
        }
    }
    // Editor cues stay quiet while playing; footsteps come from the game instead.
    let mut cues = std::mem::take(&mut ed.sounds);
    if mixer.playing {
        cues.clear();
    }
    if let Some(play) = ed.play.as_mut() {
        cues.append(&mut play.effects);
    }
    if ed.sound_effects && !mixer.effects_failed {
        // A missing audio device shouldn't interrupt editing, so effects just go quiet.
        if let Err(message) = cues.into_iter().try_for_each(|cue| mixer.effect(cue)) {
            bevy::log::warn!("Editor sound effects are off: {message}");
            mixer.effects_failed = true;
        }
    }
    let queue = ed.play.as_mut().map_or(&mut ed.preview, |p| &mut p.sounds);
    for request in std::mem::take(queue) {
        if request == Request::Reset {
            mixer.muted = false;
        }
        if mixer.muted {
            continue;
        }
        if let Err(message) = mixer.run(&ed.level.sound, request) {
            mixer.muted = mixer.playing;
            mixer.voices.clear();
            mixer.device = None;
            ed.problem = Some(if mixer.playing {
                format!(
                    "Audio playback failed\n{message}\nThe level will continue silently. Restart to retry audio."
                )
            } else {
                format!("Audio playback failed\n{message}")
            });
            break;
        }
    }
}

#[test]
fn builtins_and_bad_wav() {
    for name in BUILTINS {
        assert!(
            Sound::default()
                .samples(name)
                .unwrap()
                .any(|x| x.abs() > 0.05)
        );
    }
    assert!(wav(b"bad wave").is_err());
    let bloop: Vec<f32> = Cue::Bloop.samples().collect();
    assert!(bloop.iter().any(|x| x.abs() > 0.1) && bloop.iter().all(|x| x.abs() < 0.5));
    assert!(bloop.len() < 22050 / 4);
}

#[test]
fn effects_stay_soft() {
    let peak = |cue: Cue| cue.samples().fold(0f32, |m, x| m.max(x.abs()));
    for footing in [
        Footing::Earth,
        Footing::Grass,
        Footing::Sand,
        Footing::Snow,
        Footing::Ice,
        Footing::Boards,
    ] {
        let a: Vec<f32> = Cue::Step(footing, 1).samples().collect();
        let b: Vec<f32> = Cue::Step(footing, 2).samples().collect();
        assert_ne!(a, b, "steps vary");
        assert!(a.len() < 22050 / 5);
        assert!((0.29..0.31).contains(&peak(Cue::Step(footing, 3))));
    }
    for notch in [notch(0.05), 0, notch(10.)] {
        assert!((0.1..0.4).contains(&peak(Cue::Resize(notch))));
    }
    assert!(Cue::Resize(-40).samples().count() < 22050 / 10);
}

#[test]
fn resizing_ticks_by_notches() {
    assert_eq!(notch(1.), 0);
    assert_eq!(notch(1.07), 1);
    assert_eq!(notch(0.99), -1);
    assert!(notch(0.05) > -60 && notch(10.) < 45);
}
