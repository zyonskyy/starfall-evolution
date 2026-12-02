//! Fully procedural audio: no asset files, just synthesized PCM at startup.

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use std::f32::consts::TAU;

const RATE: u32 = 22_050;

#[derive(Default)]
pub struct Audio {
    pub shoot: Option<Sound>,
    pub hit: Option<Sound>,
    pub explode: Option<Sound>,
    pub pickup: Option<Sound>,
    pub levelup: Option<Sound>,
    pub evolve: Option<Sound>,
    pub hurt: Option<Sound>,
    pub dash: Option<Sound>,
    pub boss: Option<Sound>,
    pub music: Option<Sound>,
}

impl Audio {
    pub async fn new() -> Self {
        Self {
            shoot: load(&sfx_shoot()).await,
            hit: load(&sfx_hit()).await,
            explode: load(&sfx_explode()).await,
            pickup: load(&sfx_pickup()).await,
            levelup: load(&sfx_levelup()).await,
            evolve: load(&sfx_evolve()).await,
            hurt: load(&sfx_hurt()).await,
            dash: load(&sfx_dash()).await,
            boss: load(&sfx_boss()).await,
            music: load(&music()).await,
        }
    }

    pub fn start_music(&self) {
        if let Some(music) = &self.music {
            play_sound(
                music,
                PlaySoundParams {
                    looped: true,
                    volume: 0.16,
                },
            );
        }
    }

    pub fn play(&self, sound: &Option<Sound>, volume: f32) {
        if let Some(sound) = sound {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }
}

async fn load(samples: &[f32]) -> Option<Sound> {
    let bytes = wav(samples, RATE);
    load_sound_from_bytes(&bytes).await.ok()
}

fn wav(samples: &[f32], rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * 32_767.0) as i16;
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

struct Noise(u32);

impl Noise {
    fn new(seed: u32) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn decay(t: f32, dur: f32, power: f32) -> f32 {
    (1.0 - (t / dur).clamp(0.0, 1.0)).powf(power)
}

fn sfx_shoot() -> Vec<f32> {
    let dur = 0.085;
    let n = (dur * RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let phase = TAU * (940.0 * t - 2_600.0 * t * t);
        let attack = (t / 0.003).min(1.0);
        out.push(phase.sin() * attack * decay(t, dur, 2.2) * 0.34);
    }
    out
}

fn sfx_hit() -> Vec<f32> {
    let dur = 0.06;
    let n = (dur * RATE as f32) as usize;
    let mut noise = Noise::new(7);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let click = (TAU * 210.0 * t).sin() * 0.18;
        out.push((noise.next() * 0.22 + click) * decay(t, dur, 3.0));
    }
    out
}

fn sfx_explode() -> Vec<f32> {
    let dur = 0.38;
    let n = (dur * RATE as f32) as usize;
    let mut noise = Noise::new(19);
    let mut low = 0.0;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        low = low * 0.86 + noise.next() * 0.14;
        let boom = (TAU * (74.0 - 40.0 * t) * t).sin() * 0.35;
        out.push((low * 0.75 + boom) * decay(t, dur, 1.9) * 0.8);
    }
    out
}

fn sfx_pickup() -> Vec<f32> {
    let dur = 0.14;
    let n = (dur * RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let freq = 980.0 + 5_800.0 * t;
        out.push((TAU * freq * t).sin() * decay(t, dur, 1.5) * 0.22);
    }
    out
}

fn sfx_levelup() -> Vec<f32> {
    let notes = [523.25, 659.25, 783.99, 1_046.5];
    let dur = 0.7;
    let n = (dur * RATE as f32) as usize;
    let mut out = vec![0.0; n];
    for (index, freq) in notes.iter().enumerate() {
        let start = index as f32 * 0.09;
        for (i, slot) in out.iter_mut().enumerate() {
            let t = i as f32 / RATE as f32;
            if t < start {
                continue;
            }
            let local = t - start;
            let env = (local / 0.01).min(1.0) * (-local * 5.0).exp();
            *slot += (TAU * freq * local).sin() * env * 0.13;
        }
    }
    out
}

fn sfx_evolve() -> Vec<f32> {
    let dur = 1.25;
    let n = (dur * RATE as f32) as usize;
    let mut out = vec![0.0; n];
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let sweep = 70.0 + 430.0 * (t / dur);
        let env = (t / 0.04).min(1.0) * decay(t, dur, 1.2);
        let low = (TAU * sweep * t).sin() * 0.25;
        let high = (TAU * (sweep * 2.5) * t + 0.5).sin() * 0.08;
        let shimmer = (TAU * 1_760.0 * t).sin() * (t * 9.0).sin() * 0.03;
        *slot = (low + high + shimmer) * env;
    }
    out
}

fn sfx_hurt() -> Vec<f32> {
    let dur = 0.28;
    let n = (dur * RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let freq = 210.0 - 150.0 * (t / dur);
        let saw = ((TAU * freq * t) / TAU).fract() * 2.0 - 1.0;
        out.push(saw * decay(t, dur, 1.7) * 0.34);
    }
    out
}

fn sfx_dash() -> Vec<f32> {
    let dur = 0.22;
    let n = (dur * RATE as f32) as usize;
    let mut noise = Noise::new(41);
    let mut low = 0.0;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        low = low * 0.78 + noise.next() * 0.22;
        let env = (t / 0.02).min(1.0) * decay(t, dur, 2.0);
        out.push(low * env * 0.3);
    }
    out
}

fn sfx_boss() -> Vec<f32> {
    let dur = 1.4;
    let n = (dur * RATE as f32) as usize;
    let mut out = vec![0.0; n];
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let env = (t / 0.05).min(1.0) * decay(t, dur, 1.4);
        let a = (TAU * 55.0 * t).sin() * 0.22;
        let b = (TAU * 82.5 * t + 0.7).sin() * 0.12;
        let pulse = 0.7 + 0.3 * (TAU * 2.2 * t).sin();
        *slot = (a + b) * env * pulse;
    }
    out
}

fn music() -> Vec<f32> {
    let dur = 16.0;
    let n = (dur * RATE as f32) as usize;
    let chords = [
        [110.00, 164.81, 220.00, 277.18],
        [87.31, 130.81, 174.61, 220.00],
        [130.81, 196.00, 261.63, 329.63],
        [98.00, 146.83, 196.00, 246.94],
    ];
    let mut noise = Noise::new(97);
    let mut shimmer = 0.0;
    let mut out = vec![0.0; n];

    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let chord_index = ((t / 4.0) as usize) % chords.len();
        let local = t % 4.0;
        let chord = &chords[chord_index];

        // Soft pad with a gentle swell per chord.
        let swell = (local / 0.7).min(1.0) * ((4.0 - local) / 0.7).min(1.0);
        let mut sample = 0.0;
        for (index, freq) in chord.iter().enumerate() {
            let detune = 1.0 + index as f32 * 0.0015;
            sample += (TAU * freq * detune * t + index as f32 * 0.9).sin() * 0.045;
        }
        sample *= swell;

        // Slow sub pulse.
        sample += (TAU * chord[0] * 0.5 * t).sin() * 0.035 * swell;

        // Arpeggio sparkle.
        let step = (t / 0.5) as usize;
        let note = chord[step % chord.len()] * 2.0;
        let step_t = t % 0.5;
        sample += (TAU * note * step_t).sin() * (-step_t * 7.0).exp() * 0.035;

        // Airy noise shimmer.
        shimmer = shimmer * 0.995 + noise.next() * 0.005;
        sample += shimmer * 0.35 * (0.5 + 0.5 * (TAU * 0.07 * t).sin());

        *slot = sample;
    }

    // Fade the loop edges so the restart never clicks.
    let fade = (0.7 * RATE as f32) as usize;
    for i in 0..fade.min(n) {
        let gain = i as f32 / fade as f32;
        out[i] *= gain;
        out[n - 1 - i] *= gain;
    }
    out
}
