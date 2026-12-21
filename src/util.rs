// Small shared utilities: colors, deterministic RNG, math helpers.
#![allow(dead_code)]

use macroquad::prelude::*;

/// 0xRRGGBB -> Color
pub fn rgb(hex: u32) -> Color {
    Color::new(
        ((hex >> 16) & 255) as f32 / 255.0,
        ((hex >> 8) & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
        1.0,
    )
}

pub fn rgba(hex: u32, a: f32) -> Color {
    let mut c = rgb(hex);
    c.a = a;
    c
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

pub fn clampf(v: f32, a: f32, b: f32) -> f32 {
    if v < a { a } else if v > b { b } else { v }
}

pub fn lerpf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Deterministic PRNG (mulberry32-like).
pub struct Rng {
    a: u32,
}

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng { a: if seed == 0 { 1 } else { seed } }
    }
    pub fn next(&mut self) -> f32 {
        self.a = self.a.wrapping_add(0x6D2B_79F5);
        let mut t = self.a;
        t = (t ^ (t >> 15)).wrapping_mul(1 | t);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t));
        (((t ^ (t >> 14)) as f64) / 4294967296.0) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
    pub fn pick(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next() * n as f32) as usize % n }
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.next() < p
    }
}

/// Cheap deterministic hash in [0, 1).
pub fn hashf(i: f32) -> f32 {
    let s = (i * 127.1 + 311.7).sin() * 43758.5453;
    s - s.floor()
}

/// AABB overlap.
pub fn overlap(ax: f32, ay: f32, aw: f32, ah: f32, bx: f32, by: f32, bw: f32, bh: f32) -> bool {
    ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
}

pub fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ((ax - bx).powi(2) + (ay - by).powi(2)).sqrt()
}

pub fn sign(v: f32) -> f32 {
    if v > 0.0 { 1.0 } else if v < 0.0 { -1.0 } else { 0.0 }
}

/// Screen -> logical 480x270 view transform (letterboxed).
#[derive(Clone, Copy)]
pub struct View {
    pub scale: f32,
    pub dx: f32,
    pub dy: f32,
    pub sw: f32,
    pub sh: f32,
}

impl View {
    pub fn new() -> Self {
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / crate::data::VIEW_W).min(sh / crate::data::VIEW_H);
        let dx = (sw - crate::data::VIEW_W * scale) * 0.5;
        let dy = (sh - crate::data::VIEW_H * scale) * 0.5;
        View { scale, dx, dy, sw, sh }
    }
    pub fn to_logical(&self, sx: f32, sy: f32) -> (f32, f32) {
        ((sx - self.dx) / self.scale, (sy - self.dy) / self.scale)
    }
}

/// Blend two 0xRRGGBB colours (t=0 -> a, t=1 -> b).
pub fn mix_hex(a: u32, b: u32, t: f32) -> u32 {
    let t = clampf(t, 0.0, 1.0);
    let ar = ((a >> 16) & 255) as f32;
    let ag = ((a >> 8) & 255) as f32;
    let ab = (a & 255) as f32;
    let br = ((b >> 16) & 255) as f32;
    let bg = ((b >> 8) & 255) as f32;
    let bb = (b & 255) as f32;
    let r = (ar + (br - ar) * t) as u32;
    let g = (ag + (bg - ag) * t) as u32;
    let bl = (ab + (bb - ab) * t) as u32;
    (r << 16) | (g << 8) | bl
}

/// Lighten a 0xRRGGBB colour toward white by t (0..1).
pub fn lighten_hex(c: u32, t: f32) -> u32 {
    mix_hex(c, 0xFFFFFF, t)
}
