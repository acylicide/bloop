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

/// Editor sound effects. They play only in the editor and follow the sound effects preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// A soft bubble when an object is added.
    Bloop,
}

impl Cue {
    fn samples(self) -> SamplesBuffer<f32> {
        match self {
            Self::Bloop => {
                let rate = 22050.;
                let duration = 0.17;
                let mut phase = 0f32;
                let samples: Vec<f32> = (0..(duration * rate) as usize)
                    .map(|i| {
                        let t = i as f32 / rate;
                        // A quick upward glide, like a bubble rising through water.
                        let hz = 290. + 560. * (1. - (-t * 34.).exp());
                        phase += std::f32::consts::TAU * hz / rate;
                        let envelope = (t * 500.).min(1.) * (-t * 24.).exp();
                        0.3 * envelope * (phase.sin() + 0.12 * (phase * 2.).sin())
                    })
                    .collect();
                SamplesBuffer::new(1, rate as u32, samples)
            }
        }
    }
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
}

impl Mixer {
    fn effect(&mut self, cue: Cue) -> Result<(), String> {
        if self.device.is_none() {
            self.device = Some(OutputStream::try_default().map_err(|e| e.to_string())?);
        }
        let sink = Sink::try_new(&self.device.as_ref().unwrap().1).map_err(|e| e.to_string())?;
        sink.set_volume(0.5);
        sink.append(cue.samples());
        sink.detach();
        Ok(())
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
    for cue in std::mem::take(&mut ed.sounds) {
        if !ed.sound_effects || mixer.effects_failed || mixer.playing {
            continue;
        }
        // A missing audio device shouldn't interrupt editing, so effects just go quiet.
        if let Err(message) = mixer.effect(cue) {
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
