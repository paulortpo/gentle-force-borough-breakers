// Procedural pixel-art sprites and world drawing (no external assets).
#![allow(dead_code)]

use macroquad::prelude::*;

use crate::bg::theme;
use crate::data::*;
use crate::font;
use crate::util::*;

pub const POSE_IDLE: u8 = 0;
pub const POSE_RUN: u8 = 1;
pub const POSE_JUMP: u8 = 2;
pub const POSE_FALL: u8 = 3;
pub const POSE_CROUCH: u8 = 4;
pub const POSE_HURT: u8 = 5;
pub const POSE_DEAD: u8 = 6;

pub const EST_WALK: u8 = 0;
pub const EST_WINDUP: u8 = 1;
pub const EST_ATTACK: u8 = 2;
pub const EST_LEAP: u8 = 3;
pub const EST_DEAD: u8 = 4;

// ============================================================ CHARACTER PALETTES
pub struct CharPal {
    pub skin: u32,
    pub skin_shade: u32,
    pub hair: u32,
    pub hat: u32,
    pub top: u32,
    pub top_shade: u32,
    pub vest: u32,
    pub pants: u32,
    pub shoes: u32,
    pub accent: u32,
    pub accent2: u32,
    pub accent3: u32,
    pub glove: u32,
    pub kind: u8, // 0 google, 1 apple, 2 nvidia, 3 gentleman
}

pub fn char_pal(id: CharId) -> CharPal {
    match id {
        CharId::Google => CharPal {
            skin: 0xE8B48C, skin_shade: 0xC28E66, hair: 0x2B2B33, hat: 0x2B2B33,
            top: 0xF4F4F8, top_shade: 0xC8CCD8, vest: 0x4285F4, pants: 0x2B3550, shoes: 0xF2F2F2,
            accent: 0xEA4335, accent2: 0xFBBC05, accent3: 0x34A853, glove: 0x22222A, kind: 0,
        },
        CharId::Apple => CharPal {
            skin: 0xE8C39E, skin_shade: 0xC49A76, hair: 0xC8C8CE, hat: 0xC8C8CE,
            top: 0xE8E8EE, top_shade: 0xB8BCC8, vest: 0x1D1D1F, pants: 0x3A3F55, shoes: 0xF5F5F7,
            accent: 0x61BB46, accent2: 0xFBBC05, accent3: 0xE03A3E, glove: 0xFFFFFF, kind: 1,
        },
        CharId::Nvidia => CharPal {
            skin: 0xD9A87C, skin_shade: 0xB5855A, hair: 0xB8B8B8, hat: 0x1C1F1C,
            top: 0x1C1F1C, top_shade: 0x2E332C, vest: 0x76B900, pants: 0x22252A, shoes: 0x76B900,
            accent: 0x76B900, accent2: 0xE8FFB0, accent3: 0x9AD0FF, glove: 0x2A2A2A, kind: 2,
        },
        CharId::Gentleman => CharPal {
            skin: 0xF0D0B0, skin_shade: 0xC9A888, hair: 0x2A2A2A, hat: 0x1A1A2E,
            top: 0x1F6F6F, top_shade: 0x145050, vest: 0xFFD23F, pants: 0x1A1A2E, shoes: 0x111111,
            accent: 0xFFD23F, accent2: 0xFF3D8B, accent3: 0x2DE2E6, glove: 0xFFFFFF, kind: 3,
        },
    }
}

#[derive(Clone, Copy)]
pub struct FighterOpts {
    pub facing: i32,
    pub pose: u8,
    pub t: f32,
    pub aim: Vec2,
    pub shooting: bool,
    pub flash: bool,
    pub muzzle: f32,
    pub alpha: f32,
    pub scale: f32,
}

impl Default for FighterOpts {
    fn default() -> Self {
        FighterOpts { facing: 1, pose: POSE_IDLE, t: 0.0, aim: Vec2::new(1.0, 0.0), shooting: false, flash: false, muzzle: 0.0, alpha: 1.0, scale: 1.0 }
    }
}

pub fn draw_fighter(x: f32, y: f32, id: CharId, o: &FighterOpts) {
    let pal = char_pal(id);
    let facing = if o.facing >= 0 { 1.0 } else { -1.0 };
    let s = o.scale;
    let t = o.t;
    let alpha = o.alpha;
    let flash = o.flash;
    let p = |lx: f32, ly: f32, w: f32, h: f32, col: u32| {
        let wx = if facing > 0.0 { x + lx * s } else { x - (lx + w) * s };
        let wy = y + ly * s;
        let mut c = if flash { WHITE } else { rgb(col) };
        c.a = alpha;
        draw_rectangle(wx.round(), wy.round(), (w * s).max(1.0), (h * s).max(1.0), c);
    };
    let pose = o.pose;

    if pose == POSE_DEAD {
        p(-15.0, -5.0, 5.0, 4.0, pal.shoes);
        p(-13.0, -9.0, 11.0, 6.0, pal.pants);
        p(-3.0, -10.0, 13.0, 8.0, pal.top);
        p(-3.0, -10.0, 3.0, 8.0, pal.top_shade);
        p(9.0, -11.0, 8.0, 8.0, pal.skin);
        p(11.0, -13.0, 7.0, 3.0, pal.hat);
        p(12.0, -8.0, 1.0, 1.0, 0x111111);
        return;
    }

    let crouch = pose == POSE_CROUCH;
    let bob: f32 = match pose {
        POSE_IDLE => (t * 3.0).sin(),
        POSE_RUN => -((t * 13.0).sin().abs()) * 1.2,
        POSE_CROUCH => 7.0,
        _ => 0.0,
    };
    let leg_phase = if pose == POSE_RUN { (t * 13.0).sin() } else { 0.0 };
    let hip_y = -13.0 + bob;
    let shoulder_y = -23.0 + bob;
    let torso_top = -25.0 + bob;

    // ---- LEGS ----
    if crouch {
        p(-7.0, -6.0, 6.0, 6.0, pal.pants);
        p(1.0, -6.0, 6.0, 6.0, pal.pants);
        p(-8.0, -3.0, 7.0, 3.0, pal.shoes);
        p(1.0, -3.0, 8.0, 3.0, pal.shoes);
    } else if pose == POSE_JUMP || pose == POSE_FALL {
        let k = if pose == POSE_JUMP { 1.0 } else { 0.0 };
        p(-5.0, -14.0, 4.0, 7.0, pal.pants);
        p(-6.0, -9.0 - k, 6.0, 3.0, pal.shoes);
        p(1.0, -13.0, 4.0, 9.0, pal.pants);
        p(1.0, -6.0, 7.0, 3.0, pal.shoes);
    } else if pose == POSE_RUN {
        let a = leg_phase * 4.0;
        let b = -leg_phase * 4.0;
        let lift_a = leg_phase.max(0.0) * 2.0;
        let lift_b = (-leg_phase).max(0.0) * 2.0;
        p(-4.0 + a, hip_y, 4.0, 10.0 - lift_a, pal.pants);
        p(-5.0 + a, hip_y + 10.0 - lift_a, 6.0, 3.0, pal.shoes);
        p(b, hip_y, 4.0, 10.0 - lift_b, pal.pants);
        p(b, hip_y + 10.0 - lift_b, 6.0, 3.0, pal.shoes);
    } else {
        p(-5.0, hip_y, 4.0, 10.0, pal.pants);
        p(-6.0, hip_y + 10.0, 6.0, 3.0, pal.shoes);
        p(1.0, hip_y, 4.0, 10.0, pal.pants);
        p(1.0, hip_y + 10.0, 6.0, 3.0, pal.shoes);
    }

    // ---- TORSO ----
    let big = id == CharId::Apple;
    let tw = if big { 15.0 } else { 12.0 };
    let tx = -tw / 2.0;
    p(tx, torso_top, tw, 12.0, pal.top);
    p(tx, torso_top, 2.0, 12.0, pal.top_shade);
    match pal.kind {
        0 => {
            // Google: white jacket, blue vest panels, 4-color chest squares
            p(-6.0, torso_top, 3.0, 12.0, pal.vest);
            p(3.0, torso_top, 3.0, 12.0, pal.vest);
            p(-6.0, torso_top + 11.0, 12.0, 2.0, 0x1A1A2A);
            p(-2.0, torso_top + 3.0, 2.0, 2.0, 0x4285F4);
            p(0.0, torso_top + 3.0, 2.0, 2.0, 0xEA4335);
            p(-2.0, torso_top + 5.0, 2.0, 2.0, 0xFBBC05);
            p(0.0, torso_top + 5.0, 2.0, 2.0, 0x34A853);
        }
        1 => {
            // Apple: silver jacket over black turtleneck, rainbow armband, apple emblem
            p(-2.0, torso_top, 4.0, 9.0, pal.vest);
            p(-2.0, torso_top - 1.0, 4.0, 2.0, pal.vest);
            p(-1.0, torso_top + 3.0, 2.0, 2.0, 0xF5F5F7);
            p(-1.0, torso_top + 3.0, 2.0, 2.0, 0xE8E8EE);
            p(0.0, torso_top + 2.0, 1.0, 1.0, 0x61BB46);
            p(-4.0, torso_top + 9.0, 8.0, 2.0, pal.top_shade);
            p(3.0, torso_top + 2.0, 1.0, 1.0, 0x61BB46);
            p(4.0, torso_top + 2.0, 1.0, 1.0, 0xFBBC05);
            p(3.0, torso_top + 3.0, 1.0, 1.0, 0xE03A3E);
            p(4.0, torso_top + 3.0, 1.0, 1.0, 0x963D97);
        }
        2 => {
            // Nvidia: black leather jacket, green shirt, green lapels
            p(-3.0, torso_top, 6.0, 12.0, pal.vest);
            p(-3.0, torso_top, 2.0, 6.0, 0x5A8A00);
            p(1.0, torso_top, 2.0, 6.0, 0x5A8A00);
            p(-3.0, torso_top + 8.0, 6.0, 1.0, 0x76B900);
            p(3.0, torso_top, 3.0, 12.0, pal.top);
            p(-6.0, torso_top, 3.0, 12.0, pal.top);
            p(-4.0, torso_top + 3.0, 1.0, 5.0, 0x76B900);
            p(3.0, torso_top + 3.0, 1.0, 5.0, 0x76B900);
        }
        _ => {
            // Gentleman: teal suit, gold vest, bow tie, rose
            p(-2.0, torso_top, 4.0, 9.0, 0xFFFFFF);
            p(-4.0, torso_top + 2.0, 8.0, 8.0, pal.vest);
            p(-2.0, torso_top, 4.0, 2.0, pal.accent);
            p(-3.0, torso_top + 10.0, 6.0, 2.0, 0xFFFFFF);
            p(-1.0, torso_top + 4.0, 2.0, 2.0, 0xFFFFFF);
            p(3.0, torso_top + 2.0, 2.0, 2.0, 0xFF3D8B);
        }
    }

    // ---- HEAD ----
    let hy = -34.0 + bob + if crouch { 8.0 } else { 0.0 };
    p(-4.0, hy, 8.0, 9.0, pal.skin);
    p(-4.0, hy + 6.0, 8.0, 1.0, pal.skin_shade);
    // glasses / eyes
    if pal.kind == 3 {
        p(1.0, hy + 3.0, 1.0, 2.0, 0x111111);
        p(-1.0, hy + 2.0, 4.0, 4.0, 0xFFD23F);
        p(0.0, hy + 3.0, 2.0, 2.0, 0xDFF6FF);
        p(0.0, hy + 6.0, 5.0, 2.0, pal.hair);
        p(-1.0, hy + 7.0, 2.0, 1.0, pal.hair);
        p(-4.0, hy, 2.0, 3.0, pal.hair);
    } else {
        let lens = match pal.kind { 0 => 0x9AD0FF, 1 => 0xDFF6FF, _ => 0x76B900 };
        p(-4.0, hy + 2.0, 8.0, 1.0, 0x1A1A1A);
        p(-3.5, hy + 3.0, 3.0, 2.0, lens);
        p(0.5, hy + 3.0, 3.0, 2.0, lens);
        p(0.0, hy + 3.0, 1.0, 1.0, 0x111111);
        p(2.0, hy + 3.0, 1.0, 1.0, 0x111111);
        // hair
        match pal.kind {
            0 => { p(-5.0, hy - 3.0, 10.0, 3.0, pal.hair); p(-5.0, hy, 2.0, 4.0, pal.hair); }
            1 => { p(-5.0, hy - 3.0, 10.0, 3.0, pal.hair); p(3.0, hy - 2.0, 3.0, 2.0, pal.hair); p(-5.0, hy, 1.0, 4.0, pal.hair); }
            _ => { p(-5.0, hy - 3.0, 10.0, 3.0, pal.hair); p(3.0, hy - 2.0, 3.0, 3.0, pal.hair); p(-5.0, hy, 1.0, 3.0, pal.hair); }
        }
    }
    if pal.kind == 3 {
        // top hat
        p(-6.0, hy - 8.0, 12.0, 2.0, pal.hat);
        p(-4.0, hy - 6.0, 8.0, 4.0, pal.hat);
        p(-4.0, hy - 4.0, 8.0, 1.0, pal.accent);
    }

    // ---- ARMS ----
    let aim = o.aim;
    if o.shooting && (aim.x != 0.0 || aim.y != 0.0) {
        let ax = aim.x * facing;
        let ay = aim.y;
        let al = (ax * ax + ay * ay).sqrt().max(0.001);
        let ax = ax / al;
        let ay = ay / al;
        let sx = if crouch { -1.0 } else { 1.0 };
        let sy = if crouch { -14.0 } else { shoulder_y + 1.0 };
        p(-5.0, sy - 1.0, 3.0, 7.0, pal.top_shade);
        p(-5.0, sy + 6.0, 3.0, 3.0, pal.glove);
        let len = 10.0;
        for i in 0..4 {
            let tt = i as f32 / 3.0;
            let col = if i == 3 { pal.glove } else { pal.top };
            p(sx + ax * len * tt - 1.0, sy + ay * len * tt - 1.0, 3.0, 3.0, col);
        }
        let hx = sx + ax * len;
        let hyy = sy + ay * len;
        if ax.abs() >= ay.abs() {
            if ax > 0.0 {
                p(hx, hyy - 2.0, 7.0, 3.0, 0x2A2A33);
                p(hx + 4.0, hyy, 2.0, 2.0, 0x555566);
            } else {
                p(hx - 6.0, hyy - 2.0, 7.0, 3.0, 0x2A2A33);
                p(hx - 6.0, hyy, 2.0, 2.0, 0x555566);
            }
        } else if ay < 0.0 {
            p(hx - 2.0, hyy - 7.0, 4.0, 8.0, 0x2A2A33);
            p(hx - 1.0, hyy - 7.0, 2.0, 2.0, 0x555566);
        } else {
            p(hx - 2.0, hyy, 4.0, 8.0, 0x2A2A33);
            p(hx - 1.0, hyy + 6.0, 2.0, 2.0, 0x555566);
        }
        if o.muzzle > 0.0 {
            let mx = hx + ax * 8.0;
            let my = hyy + ay * 8.0;
            p(mx - 2.0, my - 2.0, 5.0, 5.0, 0xFFF3A0);
            p(mx - 1.0, my - 1.0, 3.0, 3.0, 0xFFD23F);
            p(mx, my, 1.0, 1.0, 0xFFFFFF);
        }
    } else if pose == POSE_RUN {
        let sw = leg_phase * 3.0;
        p(-6.0 - sw * 0.6, shoulder_y, 3.0, 8.0, pal.top_shade);
        p(-6.0 - sw * 0.6, shoulder_y + 8.0, 3.0, 3.0, pal.glove);
        p(3.0 + sw * 0.6, shoulder_y, 3.0, 8.0, pal.top);
        p(3.0 + sw * 0.6, shoulder_y + 8.0, 3.0, 3.0, pal.glove);
    } else if pose == POSE_JUMP || pose == POSE_FALL {
        p(3.0, shoulder_y - 3.0, 3.0, 7.0, pal.top);
        p(3.0, shoulder_y - 6.0, 3.0, 3.0, pal.glove);
        p(-6.0, shoulder_y + 1.0, 3.0, 7.0, pal.top_shade);
        p(-6.0, shoulder_y + 8.0, 3.0, 3.0, pal.glove);
    } else if pose == POSE_HURT {
        p(3.0, shoulder_y - 4.0, 3.0, 6.0, pal.top);
        p(-6.0, shoulder_y - 3.0, 3.0, 6.0, pal.top_shade);
    } else {
        p(3.0, shoulder_y, 3.0, 8.0, pal.top);
        p(3.0, shoulder_y + 8.0, 3.0, 3.0, pal.glove);
        p(-6.0, shoulder_y, 3.0, 8.0, pal.top_shade);
        p(-6.0, shoulder_y + 8.0, 3.0, 3.0, pal.glove);
        // Apple rainbow armband
        if pal.kind == 1 {
            p(3.0, shoulder_y + 2.0, 3.0, 1.0, 0x61BB46);
            p(3.0, shoulder_y + 3.0, 3.0, 1.0, 0xFBBC05);
            p(3.0, shoulder_y + 4.0, 3.0, 1.0, 0xE03A3E);
            p(3.0, shoulder_y + 5.0, 3.0, 1.0, 0x963D97);
        }
    }
}

// ============================================================ ENEMIES
pub struct EnemyDraw {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub facing: i32,
    pub state: u8,
    pub t: f32,
    pub seed: f32,
    pub flash: bool,
    pub dead_t: f32,
    pub muzzle: f32,
    pub angle: f32,
    pub shield_up: bool,
}

pub fn draw_enemy(e: &EnemyDraw) {
    // AI sprite path: natural size, centered on e.x, bottom at e.y (floating kinds
    // keep the procedural bob/offset). Sprites face RIGHT, so flip_x when facing left.
    if let Some(tex) = crate::art::enemy_sprite(e.kind) {
        let w = tex.width();
        let h = tex.height();
        let alpha = if e.state == EST_DEAD { (1.0 - e.dead_t / 0.8).max(0.0) } else { 1.0 };
        // hit flash tints the sprite itself (>1.0 brightens texels toward white)
        let col = if e.flash { Color::new(2.4, 2.4, 2.4, alpha) } else { Color::new(1.0, 1.0, 1.0, alpha) };
        let bottom = if e.kind == EnemyKind::Drone {
            e.y + 3.0 + (e.t * 6.0 + e.seed).sin() * 1.5 // procedural drone floats, body bottom ~y+3+bob
        } else {
            e.y
        };
        let dx = e.x - w * 0.5;
        let dy = bottom - h;
        draw_texture_ex(&tex, dx, dy, col, DrawTextureParams { dest_size: Some(vec2(w, h)), flip_x: e.facing < 0, ..Default::default() });
        if e.muzzle > 0.0 {
            let fx = e.x + if e.facing >= 0 { w * 0.5 - 1.0 } else { -(w * 0.5 - 1.0) };
            let fy = bottom - h * 0.6;
            draw_rectangle(fx - 2.0, fy - 3.0, 5.0, 6.0, rgb(0xFFF3A0));
            draw_rectangle(fx, fy - 1.0, 2.0, 2.0, rgb(0xFFD23F));
        }
        return;
    }
    let facing = if e.facing >= 0 { 1.0 } else { -1.0 };
    let alpha = if e.state == EST_DEAD { (1.0 - e.dead_t / 0.8).max(0.0) } else { 1.0 };
    let flash = e.flash;
    let p = |lx: f32, ly: f32, w: f32, h: f32, col: u32| {
        let wx = if facing > 0.0 { e.x + lx } else { e.x - (lx + w) };
        let mut c = if flash { WHITE } else { rgb(col) };
        c.a = alpha;
        draw_rectangle((wx).round(), (e.y + ly).round(), w.max(1.0), h.max(1.0), c);
    };
    let t = e.t;
    match e.kind {
        EnemyKind::Thug => {
            let sw = match e.state { EST_ATTACK => 4.0, EST_WINDUP => -3.0, _ => (t * 9.0 + e.seed).sin() * 3.0 };
            p(-5.0, -12.0, 4.0, 9.0, 0x2A3550); p(1.0, -12.0, 4.0, 9.0, 0x2A3550);
            p(-6.0, -3.0, 6.0, 3.0, 0x111111); p(1.0, -3.0, 6.0, 3.0, 0x111111);
            p(-6.0, -24.0, 12.0, 12.0, 0x4A4A5A); p(-6.0, -24.0, 3.0, 12.0, 0x34343F);
            p(-4.0, -34.0, 8.0, 9.0, 0xC68642); p(-5.0, -35.0, 10.0, 3.0, 0xC62828);
            p(1.0, -33.0, 3.0, 1.0, 0xC62828); p(1.0, -31.0, 1.0, 2.0, 0x111111);
            p(-6.0, -23.0, 3.0, 8.0, 0x34343F); p(3.0 + sw, -23.0, 3.0, 8.0, 0x4A4A5A); p(3.0 + sw, -16.0, 4.0, 4.0, 0xC68642);
        }
        EnemyKind::Gunner => {
            p(-5.0, -12.0, 4.0, 9.0, 0x1F2A20); p(1.0, -12.0, 4.0, 9.0, 0x1F2A20);
            p(-6.0, -3.0, 6.0, 3.0, 0x0C0C0C); p(1.0, -3.0, 6.0, 3.0, 0x0C0C0C);
            p(-6.0, -24.0, 12.0, 12.0, 0x3F5A3A); p(-6.0, -24.0, 3.0, 12.0, 0x2B4028);
            p(-4.0, -34.0, 8.0, 9.0, 0xC68642); p(-5.0, -36.0, 10.0, 3.0, 0x22222A); p(1.0, -32.0, 1.0, 2.0, 0x111111);
            p(3.0, -23.0, 7.0, 3.0, 0x3F5A3A); p(7.0, -23.0, 8.0, 2.0, 0x22222A); p(8.0, -22.0, 3.0, 1.0, 0x555555);
            if e.muzzle > 0.0 { p(15.0, -26.0, 4.0, 6.0, 0xFFF3A0); p(17.0, -24.0, 2.0, 2.0, 0xFFD23F); }
            p(-6.0, -22.0, 3.0, 7.0, 0x2B4028);
        }
        EnemyKind::Sniper => {
            p(-6.0, -8.0, 12.0, 8.0, 0x3A3A48); p(-7.0, -3.0, 14.0, 3.0, 0x1A1A22);
            p(-5.0, -22.0, 10.0, 14.0, 0x2F3F55); p(-5.0, -22.0, 3.0, 14.0, 0x22304A);
            p(-3.0, -31.0, 8.0, 8.0, 0xC68642); p(-4.0, -33.0, 9.0, 3.0, 0x1A1A22); p(2.0, -29.0, 2.0, 1.0, 0xFF3D3D);
            p(0.0, -20.0, 16.0, 2.0, 0x1A1A22); p(11.0, -22.0, 5.0, 2.0, 0x3A3A48); p(12.0, -23.0, 2.0, 3.0, 0x111111);
            if e.state == EST_ATTACK { p(16.0, -24.0, 2.0, 2.0, 0xFF2020); }
        }
        EnemyKind::Drone => {
            let bob = (t * 6.0 + e.seed).sin() * 1.5;
            p(-9.0, -4.0 + bob, 18.0, 7.0, 0x2A2A3A); p(-6.0, -7.0 + bob, 12.0, 3.0, 0x3F3F55);
            p(-2.0, -2.0 + bob, 4.0, 4.0, 0xFF3D3D); p(-1.0, 2.0 + bob, 2.0, 3.0, 0x1A1A22);
            let spin = ((t * 30.0 + e.seed) as i32 % 2) as f32;
            p(-14.0, -8.0 + bob, 7.0, 1.0 + spin, 0x9AA0B8); p(7.0, -8.0 + bob, 7.0, 1.0 + spin, 0x9AA0B8);
            p(-12.0, -6.0 + bob, 1.0, 3.0, 0x555A70); p(11.0, -6.0 + bob, 1.0, 3.0, 0x555A70);
            if e.muzzle > 0.0 { p(-2.0, 4.0 + bob, 4.0, 4.0, 0xFFD23F); }
        }
        EnemyKind::Bomber => {
            p(-5.0, -12.0, 4.0, 9.0, 0x3A3A48); p(1.0, -12.0, 4.0, 9.0, 0x3A3A48);
            p(-6.0, -3.0, 6.0, 3.0, 0x222222); p(1.0, -3.0, 6.0, 3.0, 0x222222);
            p(-6.0, -25.0, 12.0, 13.0, 0xC9A227); p(-6.0, -25.0, 3.0, 13.0, 0x9C7D1A);
            p(-5.0, -25.0, 2.0, 13.0, 0x22222A); p(3.0, -25.0, 2.0, 13.0, 0x22222A);
            p(-4.0, -35.0, 8.0, 9.0, 0xC68642); p(-6.0, -37.0, 12.0, 4.0, 0x2F5A2F); p(1.0, -32.0, 1.0, 2.0, 0x111111);
            p(4.0, -26.0, 4.0, 7.0, 0xC9A227); p(5.0, -21.0, 4.0, 4.0, 0x1A1A1A); p(8.0, -23.0, 2.0, 2.0, 0xFFB347);
            if e.state == EST_WINDUP { p(4.0, -32.0, 5.0, 5.0, 0x1A1A1A); p(8.0, -34.0, 2.0, 2.0, 0xFF7A1A); }
        }
        EnemyKind::Brute => {
            p(-8.0, -14.0, 6.0, 11.0, 0x3A3A48); p(2.0, -14.0, 6.0, 11.0, 0x3A3A48);
            p(-9.0, -4.0, 8.0, 4.0, 0x1A1A1A); p(2.0, -4.0, 8.0, 4.0, 0x1A1A1A);
            p(-11.0, -30.0, 22.0, 17.0, 0x5A5A70); p(-11.0, -30.0, 4.0, 17.0, 0x42425A); p(7.0, -30.0, 4.0, 17.0, 0x42425A);
            p(-6.0, -42.0, 12.0, 12.0, 0xC68642); p(-8.0, -45.0, 16.0, 5.0, 0x2A2A3A);
            p(1.0, -39.0, 2.0, 2.0, 0xFF3D3D); p(-3.0, -39.0, 2.0, 2.0, 0xFF3D3D);
            let sh = if e.shield_up { 0x8A8AA8 } else { 0x5A5A70 };
            p(9.0, -36.0, 7.0, 30.0, sh); p(10.0, -34.0, 5.0, 26.0, 0x6A6A88); p(11.0, -24.0, 3.0, 5.0, 0xFFD23F);
            p(-12.0, -28.0, 4.0, 9.0, 0x42425A);
        }
        EnemyKind::Turret => {
            p(-10.0, -6.0, 20.0, 6.0, 0x3A3A48); p(-12.0, -2.0, 24.0, 3.0, 0x22222A); p(-8.0, -9.0, 16.0, 4.0, 0x4A4A5A);
            let ang = e.angle;
            let cx = 0.0;
            let cy = -13.0;
            p(cx - 7.0, cy - 6.0, 14.0, 12.0, 0x5A5A70); p(cx - 5.0, cy - 4.0, 10.0, 4.0, 0x3A3A48);
            let bx = ang.cos() * 12.0;
            let by = ang.sin() * 12.0;
            for i in 0..4 {
                let tt = i as f32 / 3.0;
                p(cx + bx * tt - 2.0, cy + by * tt - 2.0, 5.0, 5.0, 0x2A2A3A);
            }
            p(cx + bx - 2.0, cy + by - 2.0, 4.0, 4.0, 0x15151C);
            p(cx + ang.cos() * 4.0 - 2.0, cy + ang.sin() * 4.0 - 2.0, 4.0, 4.0, 0xFF3D3D);
            if e.muzzle > 0.0 { p(cx + bx * 1.5 - 3.0, cy + by * 1.5 - 3.0, 6.0, 6.0, 0xFFF3A0); }
        }
        EnemyKind::Mutant => {
            let leap = e.state == EST_LEAP;
            let off = if leap { -4.0 } else { 0.0 };
            p(-7.0, -10.0, 5.0, 8.0, 0x3F8A3A); p(2.0, -10.0, 5.0, 8.0, 0x3F8A3A);
            p(-8.0, -3.0, 6.0, 3.0, 0x245A22); p(2.0, -3.0, 6.0, 3.0, 0x245A22);
            p(-8.0, -24.0, 16.0, 15.0, 0x4FA845); p(-8.0, -24.0, 4.0, 15.0, 0x3A8034);
            p(-5.0, -33.0, 11.0, 10.0, 0x6BC95C); p(-6.0, -35.0, 6.0, 3.0, 0x3A8034);
            p(1.0, -31.0, 3.0, 2.0, 0xFFE23F); p(5.0, -29.0, 3.0, 2.0, 0xFF3D3D);
            p(-13.0, -26.0 + off, 6.0, 12.0, 0x3A8034); p(-14.0, -15.0 + off, 4.0, 4.0, 0xD9F2C8);
            p(8.0, -26.0 + off, 6.0, 12.0, 0x3A8034); p(10.0, -15.0 + off, 4.0, 4.0, 0xD9F2C8);
            p(-3.0, -26.0, 2.0, 2.0, 0x2A5A22); p(2.0, -20.0, 2.0, 2.0, 0x2A5A22);
        }
        EnemyKind::Biker => {
            p(-18.0, -8.0, 12.0, 8.0, 0x22222A); p(8.0, -8.0, 12.0, 8.0, 0x22222A);
            p(-16.0, -6.0, 4.0, 4.0, 0x555566); p(10.0, -6.0, 4.0, 4.0, 0x555566);
            p(-12.0, -16.0, 24.0, 9.0, 0xC62828); p(-4.0, -20.0, 12.0, 6.0, 0x8A1A1A); p(6.0, -18.0, 8.0, 5.0, 0xFFD23F);
            p(-4.0, -28.0, 8.0, 10.0, 0x2A2A33); p(-3.0, -37.0, 8.0, 9.0, 0xC68642);
            p(-5.0, -39.0, 11.0, 4.0, 0x111111); p(2.0, -34.0, 2.0, 2.0, 0x111111);
            p(0.0, -30.0, 4.0, 10.0, 0x2A2A33); p(4.0, -24.0, 8.0, 3.0, 0x2A2A33);
            if e.muzzle > 0.0 { p(20.0, -22.0, 5.0, 5.0, 0xFFF3A0); }
        }
        EnemyKind::Kamikaze => {
            let blink = ((t * 14.0) as i32) % 2 == 0;
            p(-4.0, -11.0, 3.0, 8.0, 0x2A2A33); p(1.0, -11.0, 3.0, 8.0, 0x2A2A33);
            p(-5.0, -3.0, 5.0, 3.0, 0x111111); p(1.0, -3.0, 5.0, 3.0, 0x111111);
            p(-5.0, -22.0, 10.0, 11.0, 0xD32F2F); p(-5.0, -22.0, 3.0, 11.0, 0x9A1F1F); p(-3.0, -18.0, 6.0, 2.0, 0xFFD23F);
            p(-4.0, -31.0, 8.0, 9.0, 0xC68642); p(-5.0, -33.0, 10.0, 3.0, 0x1A1A1A); p(1.0, -28.0, 1.0, 2.0, 0x111111);
            p(-1.0, -37.0, 2.0, 4.0, 0x555555); p(-1.0, -39.0, 2.0, 2.0, if blink { 0xFF5722 } else { 0xFFE23F });
            if blink { p(-7.0, -26.0, 14.0, 2.0, 0xFF5028); }
        }
    }
}

// ============================================================ ITEMS / PICKUPS
pub fn weapon_letter(k: WeaponKind) -> &'static str {
    match k {
        WeaponKind::Scar => "H",
        WeaponKind::Acr => "A",
        WeaponKind::Famas => "F",
        WeaponKind::Striker => "E",
        WeaponKind::Intervention => "I",
        WeaponKind::Flamethrower => "L",
        WeaponKind::Rpg => "R",
        WeaponKind::M4 => "M",
        WeaponKind::Ump => "U",
        WeaponKind::Ak => "K",
        WeaponKind::Tar => "T",
        WeaponKind::Wa2000 => "W",
        WeaponKind::Barrett => "B",
        WeaponKind::Aa12 => "S",
        WeaponKind::Minimi => "N",
    }
}

pub fn draw_heart(x: f32, y: f32, col: Color, s: f32) {
    let rows = [".##.##.", "#######", "#######", ".#####.", "..###..", "...#..."];
    for (r, row) in rows.iter().enumerate() {
        for (c, b) in row.bytes().enumerate() {
            if b == b'#' {
                draw_rectangle(x + c as f32 * s, y + r as f32 * s, s, s, col);
            }
        }
    }
}

pub fn draw_pickup(x: f32, y: f32, drop: Drop, t: f32, seed: f32) {
    let bob = ((t * 4.0 + seed).sin() * 2.0).round();
    let px = x.round();
    let py = y.round() + bob;
    // sprite sheet variant (obj_pickups.png): one 16x16 cell per drop kind
    if let Some(tex) = crate::art::pickup_sheet() {
        let cw = tex.width() / 5.0;
        let cell = match drop {
            Drop::Health => 0.0,
            Drop::Speed => 1.0,
            Drop::Shield => 2.0,
            Drop::Life => 3.0,
            Drop::Weapon(_) => 4.0,
        };
        if let Drop::Weapon(_) = drop {
            draw_rectangle(px - 9.0, y.round() + 8.0, 18.0, 3.0, rgba(0x000000, 0.35));
        }
        draw_texture_ex(&tex, px - 8.0, py - 8.0, WHITE, DrawTextureParams {
            source: Some(Rect::new(cell * cw, 0.0, cw, tex.height())),
            dest_size: Some(vec2(16.0, 16.0)),
            ..Default::default()
        });
        if let Drop::Weapon(k) = drop {
            let col = weapon_def(k).color;
            font::text_c(weapon_letter(k), px, py - 3.0, rgb(col), 1.0);
            if (t * 6.0).sin() > 0.6 {
                draw_rectangle(px + 8.0, py - 10.0, 2.0, 2.0, WHITE);
                draw_rectangle(px - 10.0, py + 2.0, 2.0, 2.0, WHITE);
            }
        }
        return;
    }
    match drop {
        Drop::Weapon(k) => {
            let wd = weapon_def(k);
            let col = wd.color;
            draw_rectangle(px - 9.0, py + 8.0, 18.0, 3.0, rgba(0x000000, 0.35));
            draw_rectangle(px - 9.0, py - 8.0, 18.0, 15.0, rgb(0x15152A));
            draw_rectangle(px - 8.0, py - 7.0, 16.0, 13.0, rgb(col));
            draw_rectangle(px - 8.0, py - 7.0, 16.0, 3.0, rgba(0xFFFFFF, 0.35));
            draw_rectangle(px - 6.0, py - 5.0, 12.0, 9.0, rgb(0x15152A));
            font::text_c(weapon_letter(k), px, py - 3.0, rgb(col), 1.0);
            if (t * 6.0).sin() > 0.6 {
                draw_rectangle(px + 8.0, py - 10.0, 2.0, 2.0, WHITE);
                draw_rectangle(px - 10.0, py + 2.0, 2.0, 2.0, WHITE);
            }
        }
        Drop::Health => {
            draw_rectangle(px - 8.0, py - 8.0, 16.0, 15.0, rgb(0x15152A));
            draw_rectangle(px - 7.0, py - 7.0, 14.0, 13.0, rgb(0xF2F2F2));
            draw_rectangle(px - 1.0, py - 5.0, 2.0, 9.0, rgb(0xE53935));
            draw_rectangle(px - 5.0, py - 1.0, 10.0, 2.0, rgb(0xE53935));
        }
        Drop::Speed => {
            draw_rectangle(px - 8.0, py - 8.0, 16.0, 15.0, rgb(0x15152A));
            draw_rectangle(px - 7.0, py - 7.0, 14.0, 13.0, rgb(0xFFD23F));
            draw_rectangle(px, py - 7.0, 3.0, 5.0, WHITE);
            draw_rectangle(px - 3.0, py - 3.0, 6.0, 2.0, WHITE);
            draw_rectangle(px - 2.0, py - 1.0, 2.0, 5.0, WHITE);
            draw_rectangle(px - 1.0, py - 5.0, 2.0, 3.0, rgb(0xFF7A1A));
            draw_rectangle(px - 3.0, py - 1.0, 2.0, 4.0, rgb(0xFF7A1A));
        }
        Drop::Shield => {
            draw_rectangle(px - 8.0, py - 8.0, 16.0, 15.0, rgb(0x15152A));
            draw_rectangle(px - 6.0, py - 7.0, 12.0, 8.0, rgb(0x2DE2E6));
            draw_rectangle(px - 4.0, py + 1.0, 8.0, 3.0, rgb(0x2DE2E6));
            draw_rectangle(px - 2.0, py + 4.0, 4.0, 2.0, rgb(0x2DE2E6));
            draw_rectangle(px - 4.0, py - 5.0, 3.0, 6.0, rgb(0xBFF8FA));
        }
        Drop::Life => {
            draw_rectangle(px - 11.0, py - 11.0, 22.0, 22.0, rgba(0x6BFF6B, 0.22));
            draw_heart(px - 7.0, py - 6.0, rgb(0x6BFF6B), 2.0);
            draw_rectangle(px - 5.0, py - 4.0, 2.0, 2.0, WHITE);
        }
    }
}

pub fn draw_crate(x: f32, y: f32, flash: bool, t: f32) {
    let px = (x - 9.0).round();
    let py = (y - 18.0).round();
    let base = if flash { WHITE } else { rgb(0x8A5A2B) };
    let light = if flash { WHITE } else { rgb(0xA86E36) };
    let dark = if flash { WHITE } else { rgb(0x5E3A18) };
    draw_rectangle(px, py, 18.0, 18.0, base);
    draw_rectangle(px + 2.0, py + 2.0, 14.0, 14.0, light);
    draw_rectangle(px, py, 18.0, 2.0, dark);
    draw_rectangle(px, py + 16.0, 18.0, 2.0, dark);
    draw_rectangle(px, py, 2.0, 18.0, dark);
    draw_rectangle(px + 16.0, py, 2.0, 18.0, dark);
    draw_rectangle(px + 3.0, py + 3.0, 12.0, 2.0, if flash { WHITE } else { rgb(0xC98A4B) });
    draw_rectangle(px + 4.0, py + 8.0, 10.0, 2.0, rgb(0x3A2410));
    draw_rectangle(px + 4.0, py + 11.0, 10.0, 2.0, rgb(0x3A2410));
    font::text("G", px + 6.0, py + 5.0, rgb(0xFFD23F), 1.0);
    let _ = t;
}

pub fn draw_checkpoint(x: f32, active: bool, t: f32) {
    let px = x.round();
    let y = GY;
    draw_rectangle(px - 2.0, y - 46.0, 4.0, 46.0, rgb(0x1A1A2A));
    draw_rectangle(px + 2.0, y - 46.0, 16.0, 11.0, if active { rgb(0xFF3D8B) } else { rgb(0x5A5A70) });
    draw_rectangle(px + 2.0, y - 46.0, 16.0, 2.0, if active { rgb(0xFFD23F) } else { rgb(0x3A3A4A) });
    if active {
        draw_rectangle(px - 6.0, y - 52.0, 30.0, 22.0, rgba(0xFF3D8B, 0.25));
        if (t * 6.0).sin() > 0.3 {
            draw_rectangle(px + 18.0, y - 50.0, 2.0, 2.0, WHITE);
        }
    }
    draw_rectangle(px - 4.0, y - 4.0, 8.0, 4.0, if active { rgb(0x2DE2E6) } else { rgb(0x44445A) });
}

pub fn draw_tag(x: f32, y: f32, t: f32) {
    let px = x.round();
    let py = y.round();
    let pulse = 0.6 + 0.4 * (t * 5.0).sin();
    draw_rectangle(px - 8.0, py - 8.0, 58.0, 22.0, rgba(0x2DE2E6, 0.18 * pulse));
    font::draw_raw("GENTLE", px, py, rgb(0x0C1A2A), 1.0);
    font::draw_raw("GENTLE", px - 1.0, py, rgb(0x2DE2E6), 1.0);
    font::draw_raw("GENTLE", px + 1.0, py, rgb(0x2DE2E6), 1.0);
    font::draw_raw("GENTLE", px, py, rgb(0x7DF9FF), 1.0);
    if (t * 7.0 + x).sin() > 0.5 {
        draw_rectangle(px + 34.0, py - 4.0, 2.0, 2.0, WHITE);
        draw_rectangle(px - 4.0, py + 10.0, 2.0, 2.0, WHITE);
    }
}

// ============================================================ GROUND / PLATFORMS / HAZARDS
pub fn draw_ground(level: &LevelDef, cam_x: f32, _t: f32) {
    let th = theme(level.theme);
    let g = &th.ground;
    for (a, b) in &level.grounds {
        let x0 = (*a - cam_x).max(-20.0);
        let x1 = (*b - cam_x).min(VIEW_W + 20.0);
        if x1 <= 0.0 || x0 >= VIEW_W {
            continue;
        }
        let sx = x0.round();
        let sw = (x1 - x0).round();
        draw_rectangle(sx, GY, sw, VIEW_H - GY, rgb(g.asphalt));
        draw_rectangle(sx, GY + 22.0, sw, VIEW_H - GY - 22.0, rgb(g.asphalt2));
        // soft shadow under the backdrop so the playfield ground blends with the key art
        draw_rectangle(sx, GY - 3.0, sw, 3.0, rgba(0x05050E, 0.25));
        draw_rectangle(sx, GY, sw, 9.0, rgb(g.sidewalk));
        draw_rectangle(sx, GY, sw, 1.0, rgba(0xFFFFFF, 0.25));
        draw_rectangle(sx, GY + 8.0, sw, 1.0, rgba(0x000000, 0.25));
        draw_rectangle(sx, GY + 9.0, sw, 4.0, rgb(g.curb));
        draw_rectangle(sx, GY + 13.0, sw, 2.0, rgba(0x000000, 0.3));

        let start_cell = (x0 / 32.0).floor() as i32;
        let end_cell = (x1 / 32.0).ceil() as i32;
        for ci in start_cell..=end_cell {
            let wx = ci as f32 * 32.0;
            let px = (wx - cam_x).round();
            let h1 = hashf(ci as f32 * 3.7 + 1.0);
            draw_rectangle(px, GY, 1.0, 9.0, rgb(g.curb));
            if g.style != 2 && g.style != 3 && g.style != 4 {
                for k in 0..4 {
                    let hx = hashf(ci as f32 * 7.1 + k as f32 * 3.3);
                    let hy = hashf(ci as f32 * 5.9 + k as f32 * 9.1);
                    let col = if k % 2 == 0 { rgba(0xFFFFFF, 0.06) } else { rgba(0x000000, 0.22) };
                    draw_rectangle(px + (hx * 30.0).floor(), GY + 16.0 + (hy * 26.0).floor(), 3.0, 1.0 + (k % 2) as f32, col);
                }
                if h1 < 0.18 {
                    let mut cx = px + 6.0;
                    let mut cy = GY + 16.0;
                    for s in 0..5 {
                        draw_rectangle(cx, cy, 3.0, 1.0, rgba(0x000000, 0.35));
                        cx += 3.0 + (hashf(ci as f32 + s as f32) * 3.0).floor();
                        cy += 2.0;
                    }
                }
                if h1 > 0.9 {
                    let col = if g.style == 1 { rgba(0x3A4066, 1.0) } else { rgba(0x78B4FF, 0.16) };
                    draw_rectangle(px + 6.0, GY + 24.0, 20.0, 4.0, col);
                    draw_rectangle(px + 10.0, GY + 23.0, 12.0, 1.0, col);
                }
            }
        }
        if g.style == 0 || g.style == 3 {
            let cell = (x0 / 80.0).floor() as i32;
            for ci in cell..=((x1 / 80.0).ceil() as i32) {
                let px = (ci as f32 * 80.0 - cam_x).round();
                draw_rectangle(px, GY + 34.0, 34.0, 3.0, rgb(g.line));
            }
        }
        if g.style == 4 {
            // snow
            let mut px = (x0 / 20.0).floor() * 20.0;
            while px < x1 {
                let h = 1.0 + (hashf(px * 0.31) * 3.0).floor();
                draw_rectangle((px - cam_x).round(), GY - h, 20.0, h, rgb(0xF0F6FF));
                px += 20.0;
            }
            let mut px = (x0 / 16.0).floor() * 16.0;
            while px < x1 {
                if hashf(px * 0.17) > 0.6 {
                    draw_rectangle((px - cam_x).round(), GY + 16.0 + (hashf(px) * 20.0).floor(), 2.0, 1.0, rgba(0xFFFFFF, 0.8));
                }
                px += 16.0;
            }
        }
        if g.style == 2 {
            draw_rectangle(sx, GY + 4.0, sw, 2.0, rgb(0xFFD23F));
            let mut px = (x0 / 24.0).floor() * 24.0;
            while px < x1 {
                draw_rectangle((px - cam_x).round(), GY + 10.0, 1.0, 4.0, rgba(0x000000, 0.3));
                px += 24.0;
            }
        }
        if g.style == 7 || g.style == 6 {
            draw_rectangle(sx, GY + 14.0, sw, 1.0, rgba(0x7DFFA0, 0.25));
        }
    }
}

pub fn draw_platform(x: f32, y: f32, w: f32, h: f32, kind: PlatKind, cam_x: f32, t: f32, th: &crate::bg::Theme) {
    let px = (x - cam_x).round();
    let py = y.round();
    if px > VIEW_W + 20.0 || px + w < -20.0 {
        return;
    }
    let (body, top, edge) = (th.plat.0, th.plat.1, th.plat.2);
    match kind {
        PlatKind::Conveyor(dir) => {
            draw_rectangle(px, py, w, h + 4.0, rgb(0x1C1C28));
            draw_rectangle(px, py, w, 2.0, rgb(0x3A3A4A));
            let off = ((t * 40.0 * dir) % 12.0 + 12.0) % 12.0;
            let mut sx = -12.0 + off;
            while sx < w {
                let rx = px + sx.max(0.0);
                let rw = 12.0_f32.min(w - sx.max(0.0)) - 4.0;
                if rw > 0.0 {
                    draw_rectangle(rx + 2.0, py + 3.0, rw, 3.0, rgb(0xFFD23F));
                }
                sx += 12.0;
            }
            draw_rectangle(px - 3.0, py, 4.0, h + 4.0, rgb(0x6A6A8A));
            draw_rectangle(px + w - 1.0, py, 4.0, h + 4.0, rgb(0x6A6A8A));
        }
        PlatKind::MoveX(_, _, _) | PlatKind::MoveY(_, _, _) => {
            draw_rectangle(px - 2.0, py - 2.0, w + 4.0, h + 4.0, rgb(edge));
            draw_rectangle(px, py, w, h, rgb(body));
            draw_rectangle(px, py, w, 3.0, rgb(top));
            let mut sx = px + 4.0;
            while sx < px + w - 4.0 {
                draw_rectangle(sx, py + 5.0, 4.0, 2.0, rgb(0xFFD23F));
                sx += 12.0;
            }
            draw_rectangle(px, py - 3.0, w, 3.0, rgb(0xFFD23F));
        }
        PlatKind::Solid => {
            draw_rectangle(px, py, w, h + 6.0, rgb(body));
            draw_rectangle(px, py, w, 3.0, rgb(top));
            let mut bx = px;
            while bx < px + w {
                draw_rectangle(bx, py + 6.0, 1.0, h, rgb(edge));
                bx += 14.0;
            }
        }
        PlatKind::OneWay => {
            draw_rectangle(px, py, w, h, rgb(edge));
            draw_rectangle(px, py, w, h - 2.0, rgb(body));
            draw_rectangle(px, py, w, 2.0, rgb(top));
            let mut sx = px + 8.0;
            while sx < px + w - 4.0 {
                draw_rectangle(sx, py + h, 3.0, 3.0, rgba(0x000000, 0.35));
                sx += 18.0;
            }
        }
    }
}

pub fn draw_hazard(x: f32, y: f32, w: f32, h: f32, kind: HazardKind, cam_x: f32, t: f32) {
    let px = (x - cam_x).round();
    let py = y.round();
    if px > VIEW_W + 20.0 || px + w < -20.0 {
        return;
    }
    match kind {
        HazardKind::Spike => {
            draw_rectangle(px, py + h - 3.0, w, 3.0, rgb(0x1A1A22));
            let mut sx = 0.0;
            while sx < w - 4.0 {
                draw_triangle(vec2(px + sx, py + h - 2.0), vec2(px + sx + 4.0, py), vec2(px + sx + 8.0, py + h - 2.0), rgb(0xB8B8C8));
                draw_rectangle(px + sx + 2.0, py + 2.0, 2.0, 2.0, rgb(0xFF3D5A));
                sx += 8.0;
            }
        }
        HazardKind::Laser(phase) => {
            let on = (t * 4.0 + phase).sin() > -0.2;
            draw_rectangle(px - 4.0, py - 6.0, w + 8.0, 6.0, rgb(0x2A2A3A));
            draw_rectangle(px - 4.0, py + h, w + 8.0, 6.0, rgb(0x2A2A3A));
            draw_rectangle(px - 2.0, py - 4.0, w + 4.0, 2.0, rgb(0xFF3D3D));
            draw_rectangle(px - 2.0, py + h + 2.0, w + 4.0, 2.0, rgb(0xFF3D3D));
            if on {
                draw_rectangle(px, py, w, h, rgba(0xFF3C50, 0.35));
                draw_rectangle(px + (w / 2.0).floor() - 1.0, py, 2.0, h, rgb(0xFF6B7A));
                draw_rectangle(px + (w / 2.0).floor(), py, 1.0, h, WHITE);
            } else {
                let mut sy = py;
                while sy < py + h {
                    draw_rectangle(px + (w / 2.0).floor(), sy + ((t * 20.0) as i32 % 4) as f32, 1.0, 3.0, rgba(0xFF3C50, 0.5));
                    sy += 8.0;
                }
            }
        }
        HazardKind::Acid => {
            let pulse = (t * 3.0 + px * 0.1).sin() * 2.0;
            draw_rectangle(px, py - 2.0 + pulse, w, h + 4.0, rgba(0x7DFF6B, 0.35));
            draw_rectangle(px, py + 2.0 + pulse, w, 2.0, rgb(0x7DFF6B));
            for i in 0..3 {
                let ph = (t * 0.8 + i as f32 * 0.4 + px * 0.01) % 1.0;
                draw_rectangle(px + ((i * 37) as f32 % w), py + h - ph * h, 3.0, 3.0, rgba(0xC8FFB4, 0.8));
            }
        }
    }
}
