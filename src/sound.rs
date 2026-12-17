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
            Self::Step(..) => 0.2,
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

/// A short muffled footstep made from filtered noise, shaped by what is underfoot.
fn step(footing: Footing, seed: u8) -> Vec<f32> {
    let rate = EFFECT_RATE;
    let mut noise = Noise::new(seed as u32 + 1);
    // Each step is a little higher or lower, so a walk doesn't sound like a loop.
    let pitch = 0.9 + 0.2 * (noise.next() * 0.5 + 0.5);
    // Brightness of the noise, how fast it fades, length, and a soft thump under it.
    let (bright, decay, duration, thump) = match footing {
        Footing::Earth => (0.12, 34., 0.12, 0.5),
        Footing::Grass => (0.2, 28., 0.14, 0.3),
        Footing::Sand => (0.16, 20., 0.17, 0.2),
        Footing::Snow => (0.35, 22., 0.17, 0.25),
        Footing::Ice => (0.6, 60., 0.07, 0.15),
        Footing::Boards => (0.1, 30., 0.13, 1.),
    };
    let mut low = 0f32;
    let mut grain = 1f32;
    let mut samples: Vec<f32> = (0..(duration * rate) as usize)
        .map(|i| {
            let t = i as f32 / rate;
            // Snow crunches: the noise comes in tiny grains.
            if footing == Footing::Snow && i % 40 == 0 {
                grain = if noise.next() > -0.3 { 1. } else { 0.2 };
            }
            low += bright * pitch * (noise.next() * grain - low);
            let hiss = if footing == Footing::Ice {
                noise.next() * 0.5 - low
            } else {
                low
            };
            let body = (std::f32::consts::TAU * 95. * pitch * t).sin() * (-t * 45.).exp() * thump;
            let envelope = (t * 330.).min(1.) * (-t * decay).exp();
            envelope * (hiss * 3. + body * 0.4)
        })
        .collect();
    let peak = samples.iter().fold(0f32, |m, x| m.max(x.abs())).max(1e-6);
    for x in &mut samples {
        *x *= 0.3 / peak;
    }
    samples
}

/// A calm, endless breeze: two bands of soft noise that swell in slow, uneven gusts.
struct Wind {
    noise: Noise,
    low: f32,
    air: f32,
    air_low: f32,
    t: f32,
}

impl Wind {
    const RATE: u32 = 22050;
    fn new() -> Self {
        Self {
            noise: Noise::new(7),
            low: 0.,
            air: 0.,
            air_low: 0.,
            t: 0.,
        }
    }
}

impl Iterator for Wind {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let tau = std::f32::consts::TAU;
        self.t += 1. / Self::RATE as f32;
        let t = self.t;
        // Waves that never line up the same way twice, so the gusts don't repeat.
        let gust = 0.65
            + 0.15 * (tau * 0.071 * t).sin()
            + 0.12 * (tau * 0.029 * t + 1.7).sin()
            + 0.08 * (tau * 0.17 * t + 0.4).sin();
        let white = self.noise.next();
        // A deep rumble, and a softer airy rush that brightens a little in each gust.
        self.low += 0.012 * (white - self.low);
        self.air += (0.05 + 0.04 * gust) * (white - self.air);
        self.air_low += 0.01 * (self.air - self.air_low);
        let rush = self.air - self.air_low;
        // Soft clipping keeps the rare strong gust rounded instead of harsh.
        Some((0.8 * gust * (self.low * 5. + rush * 2.2 * gust)).tanh())
    }
}

impl Source for Wind {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        1
    }
    fn sample_rate(&self) -> u32 {
        Self::RATE
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

/// How loud the breeze is at full volume. Kept low so it sits under everything else.
const WIND_VOLUME: f32 = 0.12;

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
    /// The breeze, with its current volume so it can fade in and out.
    wind: Option<(Sink, f32)>,
    /// When the last resize tick played, so a fast drag doesn't rattle.
    last_tick: Option<std::time::Instant>,
    last_frame: Option<std::time::Instant>,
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
    /// Fades the breeze toward `target`, from 0 for silent to 1, over about two seconds.
    fn breeze(&mut self, target: f32) -> Result<(), String> {
        let now = std::time::Instant::now();
        let dt = self
            .last_frame
            .map_or(0., |t| (now - t).as_secs_f32().min(0.1));
        self.last_frame = Some(now);
        if self.wind.is_none() {
            if target <= 0. {
                return Ok(());
            }
            let sink = self.sink()?;
            sink.set_volume(0.);
            sink.append(Wind::new());
            self.wind = Some((sink, 0.));
        }
        let (sink, level) = self.wind.as_mut().unwrap();
        let rate = 0.5 * dt;
        *level = if *level < target {
            (*level + rate).min(target)
        } else {
            (*level - rate).max(target)
        };
        sink.set_volume(*level * WIND_VOLUME);
        if *level <= 0. {
            sink.pause();
        } else {
            sink.play();
        }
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
    // Editor cues stay quiet while playing; footsteps come from the game instead.
    let mut cues = std::mem::take(&mut ed.sounds);
    if mixer.playing {
        cues.clear();
    }
    if let Some(play) = ed.play.as_mut() {
        cues.append(&mut play.effects);
    }
    let halted = ed.paused
        || ed
            .play
            .as_ref()
            .is_some_and(|p| p.script_error.is_some() && !p.error_dismissed);
    if ed.sound_effects && !mixer.effects_failed {
        // A stormy level gets a little more wind, but it stays a breeze.
        let target = if halted {
            0.
        } else {
            1. + 0.3 * ed.level.storm.clamp(0., 2.)
        };
        // A missing audio device shouldn't interrupt editing, so effects just go quiet.
        let result = cues
            .into_iter()
            .try_for_each(|cue| mixer.effect(cue))
            .and_then(|()| mixer.breeze(target));
        if let Err(message) = result {
            bevy::log::warn!("Editor sound effects are off: {message}");
            mixer.effects_failed = true;
            mixer.wind = None;
        }
    } else if let Some((sink, level)) = mixer.wind.as_mut() {
        sink.pause();
        *level = 0.;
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
            mixer.wind = None;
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
    // The breeze is steady and quiet: no clipping, no silence, no runaway level.
    let wind: Vec<f32> = Wind::new().take(22050 * 30).collect();
    let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
    let whole = rms(&wind);
    assert!((0.05..0.6).contains(&whole));
    assert!(wind.iter().all(|x| x.abs() < 1.));
    for second in wind.chunks(22050) {
        assert!(rms(second) > whole * 0.3);
    }
}

#[test]
fn resizing_ticks_by_notches() {
    assert_eq!(notch(1.), 0);
    assert_eq!(notch(1.07), 1);
    assert_eq!(notch(0.99), -1);
    assert!(notch(0.05) > -60 && notch(10.) < 45);
}
