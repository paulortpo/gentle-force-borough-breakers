// Procedural chiptune music + SFX synthesized into WAV bytes and played through macroquad audio.
#![allow(dead_code)]

use std::collections::HashMap;

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};

use crate::data::MusicId;
use crate::util::Rng;

const SR: u32 = 22050;

pub const SFX_NAMES: [&str; 27] = [
    "shoot", "spread", "laser", "flame", "rocket", "explosion", "big_explosion", "jump", "land", "hurt", "hit",
    "enemy_die", "crate", "pickup", "powerup", "life", "checkpoint", "tag", "boss_hit", "boss_die", "boss_warn",
    "menu", "select", "death", "win", "lose", "konami",
];

pub const ALL_MUSIC: [MusicId; 13] = [
    MusicId::Title, MusicId::L1, MusicId::L2, MusicId::L3, MusicId::L4, MusicId::L5, MusicId::L6,
    MusicId::L7, MusicId::L8, MusicId::L9, MusicId::L10, MusicId::Boss, MusicId::BossFinal,
];

// ============================================================ WAV BUFFER
struct Buf {
    samples: Vec<f32>,
    wrap: bool,
}

impl Buf {
    fn new(secs: f32, wrap: bool) -> Self {
        Buf { samples: vec![0.0; (secs * SR as f32).max(1.0) as usize], wrap }
    }

    #[inline]
    fn add(&mut self, i: usize, v: f32) {
        let n = self.samples.len();
        if n == 0 {
            return;
        }
        let idx = if self.wrap { i % n } else { i };
        if idx < n {
            self.samples[idx] += v;
        }
    }

    /// wave: 0 square, 1 saw, 2 triangle, 3 sine
    fn tone(&mut self, start: f32, dur: f32, wave: u8, f0: f32, f1: f32, vol: f32, attack: f32) {
        let s0 = (start * SR as f32) as usize;
        let n = (dur * SR as f32).max(1.0) as usize;
        let mut phase = 0.0f32;
        for i in 0..n {
            let t = i as f32 / SR as f32;
            let f = if (f1 - f0).abs() > 0.01 && dur > 0.0 {
                f0 * (f1 / f0).powf((t / dur).min(1.0))
            } else {
                f0
            };
            phase += f / SR as f32;
            let p = phase - phase.floor();
            let w = match wave {
                0 => if p < 0.5 { 1.0 } else { -1.0 },
                1 => 2.0 * p - 1.0,
                2 => if p < 0.5 { 4.0 * p - 1.0 } else { 3.0 - 4.0 * p },
                _ => (p * std::f32::consts::TAU).sin(),
            };
            let env = if t < attack {
                t / attack.max(0.0001)
            } else {
                ((dur - t) / (dur - attack).max(0.0001)).clamp(0.0, 1.0).powf(1.3)
            };
            self.add(s0 + i, w * vol * env);
        }
    }

    fn noise(&mut self, start: f32, dur: f32, vol: f32, cutoff: f32, highpass: bool, rnd: &mut Rng) {
        let s0 = (start * SR as f32) as usize;
        let n = (dur * SR as f32).max(1.0) as usize;
        let k = 1.0 - (-2.0 * std::f32::consts::PI * cutoff / SR as f32).exp();
        let mut lp = 0.0f32;
        for i in 0..n {
            let t = i as f32 / SR as f32;
            let white = rnd.next() * 2.0 - 1.0;
            lp += (white - lp) * k;
            let s = if highpass { white - lp } else { lp };
            let env = (1.0 - t / dur).clamp(0.0, 1.0).powf(1.5);
            self.add(s0 + i, s * vol * env);
        }
    }

    fn kick(&mut self, start: f32, vol: f32) {
        let s0 = (start * SR as f32) as usize;
        let n = (0.16 * SR as f32) as usize;
        let mut phase = 0.0f32;
        for i in 0..n {
            let t = i as f32 / SR as f32;
            let f = if t < 0.11 { 155.0 * (44.0f32 / 155.0).powf(t / 0.11) } else { 44.0 };
            phase += f / SR as f32;
            let p = phase - phase.floor();
            let w = (p * std::f32::consts::TAU).sin();
            let env = (1.0 - t / 0.16).clamp(0.0, 1.0).powf(2.0);
            self.add(s0 + i, w * vol * env);
        }
    }

    fn snare(&mut self, start: f32, vol: f32, rnd: &mut Rng) {
        self.noise(start, 0.13, vol * 0.9, 1800.0, false, rnd);
        let s0 = (start * SR as f32) as usize;
        let n = (0.1 * SR as f32) as usize;
        let mut phase = 0.0f32;
        for i in 0..n {
            let t = i as f32 / SR as f32;
            let f = 195.0 * (110.0f32 / 195.0).powf((t / 0.08).min(1.0));
            phase += f / SR as f32;
            let p = phase - phase.floor();
            let w = if p < 0.5 { 4.0 * p - 1.0 } else { 3.0 - 4.0 * p };
            let env = (1.0 - t / 0.1).clamp(0.0, 1.0).powf(1.5);
            self.add(s0 + i, w * vol * 0.45 * env);
        }
    }

    fn hat(&mut self, start: f32, vol: f32, rnd: &mut Rng) {
        self.noise(start, 0.035, vol, 7200.0, true, rnd);
    }

    fn to_wav(&self) -> Vec<u8> {
        let n = self.samples.len();
        let mut out = Vec::with_capacity(44 + n * 2);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&((36 + n * 2) as u32).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes()); // PCM
        out.extend_from_slice(&1u16.to_le_bytes()); // mono
        out.extend_from_slice(&SR.to_le_bytes());
        out.extend_from_slice(&(SR * 2).to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&((n * 2) as u32).to_le_bytes());
        for s in &self.samples {
            let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
            out.extend_from_slice(&v.to_le_bytes());
        }
        out
    }
}

fn midi_to_freq(m: i32) -> f32 {
    440.0 * 2f32.powf((m as f32 - 69.0) / 12.0)
}

// ============================================================ SFX
fn arp(b: &mut Buf, notes: &[f32], wave: u8, step: f32, dur: f32, vol: f32) {
    for (i, f) in notes.iter().enumerate() {
        b.tone(i as f32 * step, dur, wave, *f, *f, vol, 0.004);
    }
}

fn sfx_wav(name: &str) -> Vec<u8> {
    let mut rnd = Rng::new(0xC0FFEE);
    let b: Buf = match name {
        "shoot" => {
            let mut b = Buf::new(0.14, false);
            b.tone(0.0, 0.07, 0, 920.0, 250.0, 0.32, 0.004);
            b.noise(0.0, 0.04, 0.12, 3000.0, true, &mut rnd);
            b
        }
        "spread" => {
            let mut b = Buf::new(0.16, false);
            b.tone(0.0, 0.09, 0, 720.0, 190.0, 0.34, 0.004);
            b.noise(0.0, 0.1, 0.25, 1900.0, false, &mut rnd);
            b
        }
        "laser" => {
            let mut b = Buf::new(0.22, false);
            b.tone(0.0, 0.16, 1, 1700.0, 240.0, 0.3, 0.004);
            b.tone(0.0, 0.1, 0, 2400.0, 600.0, 0.12, 0.004);
            b
        }
        "flame" => {
            let mut b = Buf::new(0.1, false);
            b.noise(0.0, 0.07, 0.22, 950.0, false, &mut rnd);
            b
        }
        "rocket" => {
            let mut b = Buf::new(0.36, false);
            b.tone(0.0, 0.3, 1, 230.0, 65.0, 0.42, 0.004);
            b.noise(0.0, 0.3, 0.3, 750.0, false, &mut rnd);
            b
        }
        "explosion" => {
            let mut b = Buf::new(0.6, false);
            b.noise(0.0, 0.5, 0.75, 950.0, false, &mut rnd);
            b.tone(0.0, 0.42, 3, 130.0, 32.0, 0.55, 0.004);
            b
        }
        "big_explosion" => {
            let mut b = Buf::new(1.1, false);
            b.noise(0.0, 0.95, 0.85, 1500.0, false, &mut rnd);
            b.tone(0.0, 0.85, 1, 160.0, 22.0, 0.45, 0.004);
            b
        }
        "jump" => {
            let mut b = Buf::new(0.18, false);
            b.tone(0.0, 0.13, 0, 280.0, 640.0, 0.25, 0.004);
            b
        }
        "land" => {
            let mut b = Buf::new(0.1, false);
            b.noise(0.0, 0.06, 0.25, 420.0, false, &mut rnd);
            b
        }
        "hurt" => {
            let mut b = Buf::new(0.3, false);
            b.tone(0.0, 0.22, 1, 350.0, 85.0, 0.4, 0.004);
            b.noise(0.0, 0.18, 0.25, 1200.0, false, &mut rnd);
            b
        }
        "hit" => {
            let mut b = Buf::new(0.08, false);
            b.tone(0.0, 0.045, 0, 520.0, 300.0, 0.22, 0.002);
            b
        }
        "enemy_die" => {
            let mut b = Buf::new(0.3, false);
            b.noise(0.0, 0.22, 0.4, 1700.0, false, &mut rnd);
            b.tone(0.0, 0.18, 0, 420.0, 85.0, 0.22, 0.004);
            b
        }
        "crate" => {
            let mut b = Buf::new(0.2, false);
            b.noise(0.0, 0.14, 0.4, 1300.0, false, &mut rnd);
            b
        }
        "pickup" => {
            let mut b = Buf::new(0.28, false);
            arp(&mut b, &[523.0, 659.0, 784.0], 2, 0.055, 0.09, 0.3);
            b
        }
        "powerup" => {
            let mut b = Buf::new(0.4, false);
            arp(&mut b, &[392.0, 523.0, 659.0, 784.0, 1046.0], 0, 0.05, 0.1, 0.25);
            b
        }
        "life" => {
            let mut b = Buf::new(0.62, false);
            arp(&mut b, &[523.0, 659.0, 784.0, 1046.0, 1318.0], 2, 0.08, 0.14, 0.32);
            b
        }
        "checkpoint" => {
            let mut b = Buf::new(0.32, false);
            arp(&mut b, &[660.0, 880.0], 0, 0.1, 0.14, 0.28);
            b
        }
        "tag" => {
            let mut b = Buf::new(0.32, false);
            arp(&mut b, &[880.0, 1174.0, 1568.0, 2093.0], 2, 0.05, 0.12, 0.3);
            b
        }
        "boss_hit" => {
            let mut b = Buf::new(0.1, false);
            b.tone(0.0, 0.06, 0, 210.0, 120.0, 0.3, 0.002);
            b
        }
        "boss_die" => {
            let mut b = Buf::new(1.3, false);
            b.noise(0.0, 1.1, 0.8, 2000.0, false, &mut rnd);
            b.tone(0.0, 1.0, 1, 300.0, 28.0, 0.4, 0.004);
            b
        }
        "boss_warn" => {
            let mut b = Buf::new(0.62, false);
            b.tone(0.0, 0.25, 0, 440.0, 660.0, 0.28, 0.004);
            b.tone(0.3, 0.25, 0, 660.0, 440.0, 0.28, 0.004);
            b
        }
        "menu" => {
            let mut b = Buf::new(0.08, false);
            b.tone(0.0, 0.05, 0, 660.0, 660.0, 0.18, 0.002);
            b
        }
        "select" => {
            let mut b = Buf::new(0.2, false);
            b.tone(0.0, 0.06, 0, 880.0, 880.0, 0.22, 0.002);
            b.tone(0.06, 0.08, 0, 1320.0, 1320.0, 0.22, 0.002);
            b
        }
        "death" => {
            let mut b = Buf::new(0.9, false);
            for (i, f) in [440.0f32, 349.0, 262.0, 196.0].iter().enumerate() {
                b.tone(i as f32 * 0.14, 0.22, 1, *f, *f * 0.8, 0.3, 0.004);
            }
            b
        }
        "win" => {
            let mut b = Buf::new(1.1, false);
            arp(&mut b, &[523.0, 659.0, 784.0, 1046.0, 784.0, 1046.0, 1318.0], 0, 0.11, 0.16, 0.26);
            b
        }
        "lose" => {
            let mut b = Buf::new(1.3, false);
            arp(&mut b, &[392.0, 330.0, 262.0, 196.0], 2, 0.22, 0.3, 0.3);
            b
        }
        "konami" => {
            let mut b = Buf::new(0.6, false);
            arp(&mut b, &[523.0, 659.0, 784.0, 1046.0, 1318.0, 1568.0], 0, 0.07, 0.12, 0.25);
            b
        }
        _ => Buf::new(0.05, false),
    };
    b.to_wav()
}

// ============================================================ MUSIC
struct TrackDef {
    bpm: f32,
    root: i32,
    style: &'static str,
    prog: [i32; 4],
    seed: u32,
    arp: bool,
    lead_wave: u8,
    bass_wave: u8,
    extra_kick: bool,
    lead_rest: f32,
}

fn track_def(id: MusicId) -> TrackDef {
    match id {
        MusicId::Title => TrackDef { bpm: 96.0, root: 45, style: "hiphop", prog: [0, 0, 8, 7], seed: 7, arp: true, lead_wave: 2, bass_wave: 2, extra_kick: false, lead_rest: 0.1 },
        MusicId::L1 => TrackDef { bpm: 112.0, root: 45, style: "funk", prog: [0, 0, 8, 10], seed: 11, arp: false, lead_wave: 0, bass_wave: 0, extra_kick: false, lead_rest: 0.1 },
        MusicId::L2 => TrackDef { bpm: 118.0, root: 48, style: "hiphop", prog: [0, 8, 10, 7], seed: 23, arp: true, lead_wave: 0, bass_wave: 0, extra_kick: false, lead_rest: 0.1 },
        MusicId::L3 => TrackDef { bpm: 126.0, root: 43, style: "driving", prog: [0, 0, 5, 7], seed: 31, arp: false, lead_wave: 0, bass_wave: 0, extra_kick: false, lead_rest: 0.1 },
        MusicId::L4 => TrackDef { bpm: 122.0, root: 41, style: "techno", prog: [0, 0, 3, 5], seed: 41, arp: false, lead_wave: 1, bass_wave: 0, extra_kick: false, lead_rest: 0.1 },
        MusicId::L5 => TrackDef { bpm: 138.0, root: 40, style: "rock", prog: [0, 5, 7, 10], seed: 53, arp: false, lead_wave: 1, bass_wave: 0, extra_kick: true, lead_rest: 0.1 },
        MusicId::L6 => TrackDef { bpm: 104.0, root: 47, style: "chill", prog: [0, 8, 3, 10], seed: 61, arp: true, lead_wave: 2, bass_wave: 2, extra_kick: false, lead_rest: 0.1 },
        MusicId::L7 => TrackDef { bpm: 128.0, root: 42, style: "funk", prog: [0, 3, 5, 7], seed: 71, arp: false, lead_wave: 0, bass_wave: 0, extra_kick: false, lead_rest: 0.1 },
        MusicId::L8 => TrackDef { bpm: 132.0, root: 39, style: "techno", prog: [0, 1, 0, 6], seed: 83, arp: true, lead_wave: 1, bass_wave: 0, extra_kick: false, lead_rest: 0.1 },
        MusicId::L9 => TrackDef { bpm: 110.0, root: 50, style: "driving", prog: [0, 7, 8, 10], seed: 97, arp: true, lead_wave: 2, bass_wave: 0, extra_kick: false, lead_rest: 0.1 },
        MusicId::L10 => TrackDef { bpm: 144.0, root: 38, style: "rock", prog: [0, 1, 8, 10], seed: 103, arp: false, lead_wave: 1, bass_wave: 0, extra_kick: true, lead_rest: 0.1 },
        MusicId::Boss => TrackDef { bpm: 152.0, root: 41, style: "boss", prog: [0, 0, 1, 0], seed: 113, arp: false, lead_wave: 1, bass_wave: 0, extra_kick: true, lead_rest: 0.08 },
        MusicId::BossFinal => TrackDef { bpm: 162.0, root: 38, style: "boss", prog: [0, 1, 0, 6], seed: 127, arp: true, lead_wave: 1, bass_wave: 0, extra_kick: true, lead_rest: 0.08 },
    }
}

fn style(name: &str) -> (&'static str, &'static str, &'static str, &'static str, &'static str, f32) {
    match name {
        "hiphop" => ("x..x..x...x.x...", "x......x..x.....", "....x.......x...", "x.x.x.x.x.x.x.x.", "x..x..x.x..x..x.", 0.14),
        "funk" => ("x.x..x.x.x..x.xx", "x..x..x...x..x..", "....x.......x..x", "x.x.x.x.x.x.x.x.", "x.x.x..x.x.x..x.", 0.06),
        "driving" => ("x.x.x.x.x.x.x.x.", "x...x...x...x...", "....x.......x...", "xxxxxxxxxxxxxxxx", "x..x..x.x..x..x.", 0.0),
        "techno" => ("x..x..x..x..x..x", "x...x...x...x...", "....x.......x...", "..x...x...x...x.", "x...x...x...x...", 0.0),
        "rock" => ("x.x.x.xxx.x.x.xx", "x..x..x.x..x..x.", "....x.......x...", "xxxxxxxxxxxxxxxx", "x.x..x.x.x..x.x.", 0.0),
        "chill" => ("x.......x..x....", "x......x..x.....", "....x.......x...", "x.x.x.x.x.x.x.x.", "x...x...x...x...", 0.16),
        _ => ("xx.xx.xx.xx.xx.x", "x..x..x.x..x..x.", "....x.......x...", "xxxxxxxxxxxxxxxx", "x.x.x.x.x.x.x.x.", 0.0),
    }
}

fn music_wav(id: MusicId) -> Vec<u8> {
    let d = track_def(id);
    let (bass_pat, kick_pat, snare_pat, hat_pat, lead_pat, swing) = style(d.style);
    let mut rnd = Rng::new(d.seed);
    let steps: usize = 128; // 8 bars of 16 steps
    let step_dur = 60.0 / d.bpm / 4.0;
    let total = steps as f32 * step_dur;
    let penta = [0, 3, 5, 7, 10];

    let mut bass: Vec<Option<i32>> = vec![None; steps];
    let mut lead: Vec<Option<i32>> = vec![None; steps];
    let mut arp: Vec<Option<i32>> = vec![None; steps];

    for s in 0..steps {
        let bar = s / 16;
        let root = d.root + d.prog[bar % 4];
        if bass_pat.as_bytes()[s % 16] == b'x' {
            let pick = rnd.next();
            let off = if pick > 0.84 { 12 } else if pick > 0.64 { 7 } else { 0 };
            bass[s] = Some(root + off);
        }
    }
    let mut idx: i32 = 7 + rnd.pick(3) as i32;
    for bar in 0..8 {
        if rnd.chance(d.lead_rest) {
            continue;
        }
        let root = d.root + d.prog[bar % 4] + 24;
        for i in 0..16 {
            if lead_pat.as_bytes()[i] != b'x' {
                continue;
            }
            if rnd.chance(0.1) {
                continue;
            }
            idx += rnd.pick(5) as i32 - 2;
            idx = idx.clamp(0, penta.len() as i32 * 3 - 1);
            let oct = idx / 5;
            lead[bar * 16 + i] = Some(root + penta[(idx % 5) as usize] + oct * 12);
        }
    }
    if d.arp {
        let chord = [0, 3, 7, 12];
        let mut s = 0;
        while s < steps {
            let bar = s / 16;
            arp[s] = Some(d.root + d.prog[bar % 4] + 24 + chord[(s / 2) % 4]);
            s += 2;
        }
    }

    let mut buf = Buf::new(total, true);
    for s in 0..steps {
        let t = s as f32 * step_dur + if s % 2 == 1 { swing * step_dur } else { 0.0 };
        if let Some(n) = bass[s] {
            let f = midi_to_freq(n);
            buf.tone(t, step_dur * 0.8, d.bass_wave, f, f, 0.24, 0.004);
        }
        if let Some(n) = lead[s] {
            let f = midi_to_freq(n);
            buf.tone(t, step_dur * 0.78, d.lead_wave, f, f, 0.15, 0.004);
        }
        if let Some(n) = arp[s] {
            let f = midi_to_freq(n);
            buf.tone(t, step_dur * 0.5, 2, f, f, 0.08, 0.002);
        }
        let m = s % 16;
        let mut kick = kick_pat.as_bytes()[m] == b'x';
        if d.extra_kick && m == 14 {
            kick = true;
        }
        let mut snare = snare_pat.as_bytes()[m] == b'x';
        if d.style == "boss" && m == 8 {
            snare = true;
        }
        if kick {
            buf.kick(t, 0.5);
        }
        if snare {
            buf.snare(t, 0.3, &mut rnd);
        }
        if hat_pat.as_bytes()[m] == b'x' {
            buf.hat(t, 0.09, &mut rnd);
        }
    }
    for x in buf.samples.iter_mut() {
        *x = (*x * 0.85).clamp(-1.0, 1.0);
    }
    buf.to_wav()
}

// ============================================================ ENGINE
pub struct AudioEngine {
    pub muted: bool,
    pub current: Option<MusicId>,
    pub playing: bool,
    music: HashMap<MusicId, Sound>,
    sfx: HashMap<&'static str, Sound>,
}

impl AudioEngine {
    pub async fn new(muted: bool) -> Self {
        let mut music = HashMap::new();
        for id in ALL_MUSIC {
            let wav = music_wav(id);
            if let Ok(s) = load_sound_from_bytes(&wav).await {
                music.insert(id, s);
            }
        }
        let mut sfx = HashMap::new();
        for name in SFX_NAMES {
            let wav = sfx_wav(name);
            if let Ok(s) = load_sound_from_bytes(&wav).await {
                sfx.insert(name, s);
            }
        }
        AudioEngine { muted, current: None, playing: false, music, sfx }
    }

    pub fn play_music(&mut self, id: MusicId) {
        if self.current == Some(id) && self.playing {
            return;
        }
        self.stop_music();
        self.current = Some(id);
        if self.muted {
            return;
        }
        if let Some(s) = self.music.get(&id) {
            play_sound(s, PlaySoundParams { looped: true, volume: 0.5 });
            self.playing = true;
        }
    }

    pub fn stop_music(&mut self) {
        if self.playing {
            if let Some(id) = self.current {
                if let Some(s) = self.music.get(&id) {
                    stop_sound(s);
                }
            }
        }
        self.playing = false;
    }

    /// Stops playback but keeps the current track id so resume_music() can continue it.
    pub fn pause_music(&mut self) {
        self.stop_music();
    }

    pub fn resume_music(&mut self) {
        if self.playing || self.muted {
            return;
        }
        if let Some(id) = self.current {
            if let Some(s) = self.music.get(&id) {
                play_sound(s, PlaySoundParams { looped: true, volume: 0.5 });
                self.playing = true;
            }
        }
    }

    pub fn sfx(&self, name: &str) {
        if self.muted {
            return;
        }
        if let Some(s) = self.sfx.get(name) {
            play_sound(s, PlaySoundParams { looped: false, volume: 0.9 });
        }
    }

    pub fn set_muted(&mut self, m: bool) {
        if self.muted == m {
            return;
        }
        self.muted = m;
        if m {
            self.stop_music();
        } else {
            self.resume_music();
        }
    }
}
