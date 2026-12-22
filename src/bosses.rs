// Boss AI (10 bosses, final boss with 3 phases) + boss pixel art.
#![allow(dead_code)]

use macroquad::prelude::*;

use crate::audio::AudioEngine;
use crate::data::*;
use crate::font;
use crate::game::*;
use crate::gfx::*;
use crate::util::*;

fn player_pts(players: &[Player]) -> Vec<(usize, f32, f32)> {
    let mut v = Vec::new();
    for (i, p) in players.iter().enumerate() {
        if !p.out && !p.dead {
            v.push((i, p.x, p.y));
        }
    }
    v
}

impl Game {
    pub fn create_boss(&self, kind: BossKind) -> Boss {
        let def = boss_def(kind);
        let ax = self.level.arena_x();
        let (x, y) = match kind {
            BossKind::Mook => (ax + 330.0, GY),
            BossKind::Sniper => (ax + 85.0, 140.0),
            BossKind::Train => (ax + 370.0, GY),
            BossKind::Mech => (ax + 330.0, GY),
            BossKind::Reaper => (ax + 390.0, GY),
            BossKind::Frost => (ax + 340.0, GY - 12.0),
            BossKind::Crusher => (ax + 330.0, GY),
            BossKind::Mutant => (ax + 330.0, GY),
            BossKind::Warden => (ax + 340.0, 176.0),
            BossKind::Kingpin => (ax + 340.0, GY),
        };
        Boss {
            kind,
            name: def.name,
            title: def.title,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            hp: def.hp,
            max_hp: def.hp,
            w: def.w,
            h: def.h,
            facing: -1,
            phase: 1,
            state: 0,
            state_t: 0.0,
            timer: 1.0,
            cooldown: 0.0,
            flash: 0.0,
            dead: false,
            dead_t: 0.0,
            invuln: 0.0,
            arena_x: ax,
            on_ground: true,
            attack_i: 0,
            teleport_i: 0,
            ring_angle: 0.0,
            burst: 0,
            var: 0.0,
            muzzle: 0.0,
            contact_cd: 0.0,
            summoned: false,
            summoned2: false,
            base_y: y,
            charge_dir: 1.0,
        }
    }

    fn boss_teleport(&mut self, b: &mut Boss, low: bool) {
        for k in 0..10 {
            let a = k as f32 * 0.628;
            self.particles.push(Particle { x: b.x, y: b.y - 30.0, vx: a.cos() * 90.0, vy: a.sin() * 90.0, life: 0.35, max_life: 0.35, size: 3.0, color: 0xB967FF, grav: 0.0 });
        }
        let ax = b.arena_x;
        b.x = ax + 70.0 + self.rng.next() * 340.0;
        if low {
            b.y = 178.0;
        } else {
            b.y = 176.0;
        }
        b.invuln = 0.25;
        for k in 0..10 {
            let a = k as f32 * 0.628;
            self.particles.push(Particle { x: b.x, y: b.y - 30.0, vx: a.cos() * 90.0, vy: a.sin() * 90.0, life: 0.35, max_life: 0.35, size: 3.0, color: 0x2DE2E6, grav: 0.0 });
        }
    }

    pub fn update_boss(&mut self, dt: f32, audio: &mut AudioEngine) {
        let mut b = match self.boss.take() {
            Some(b) => b,
            None => return,
        };
        let t = self.time;
        let ax = b.arena_x;
        b.flash = (b.flash - dt).max(0.0);
        b.invuln = (b.invuln - dt).max(0.0);
        b.muzzle = (b.muzzle - dt).max(0.0);
        b.contact_cd = (b.contact_cd - dt).max(0.0);

        if b.dead {
            b.dead_t += dt;
            let tick_now = (b.dead_t * 10.0) as i32;
            let tick_prev = ((b.dead_t - dt) * 10.0) as i32;
            if tick_now != tick_prev && b.dead_t < 2.2 {
                let ox = (self.rng.next() - 0.5) * b.w;
                let oy = (self.rng.next() - 0.5) * b.h;
                self.spawn_explosion_fx(b.x + ox, b.y - b.h * 0.5 + oy, 26.0, false);
                audio.sfx("explosion");
            }
            self.boss = Some(b);
            return;
        }
        if self.boss_intro > 0.0 {
            self.boss = Some(b);
            return;
        }

        b.state_t -= dt;
        b.timer -= dt;
        b.cooldown -= dt;
        let target = self.nearest_player(b.x, b.y - b.h * 0.5);
        let enraged = b.hp < b.max_hp * 0.5;

        match b.kind {
            BossKind::Mook => {
                b.y = GY;
                if let Some((pi, tx, _ty)) = target {
                    let dx = tx - b.x;
                    let adx = dx.abs();
                    b.facing = if dx >= 0.0 { 1 } else { -1 };
                    match b.state {
                        0 => {
                            b.vx = if adx > 60.0 { b.facing as f32 * if enraged { 110.0 } else { 80.0 } } else { 0.0 };
                            if b.timer <= 0.0 {
                                if adx < 74.0 {
                                    b.state = 6;
                                    b.state_t = 0.25;
                                    b.vx = 0.0;
                                } else if b.attack_i % 2 == 0 {
                                    b.state = 1;
                                    b.state_t = if enraged { 0.4 } else { 0.55 };
                                    b.charge_dir = b.facing as f32;
                                    b.vx = 0.0;
                                    b.attack_i += 1;
                                } else {
                                    b.state = 3;
                                    b.state_t = if enraged { 0.3 } else { 0.42 };
                                    b.vx = 0.0;
                                    b.attack_i += 1;
                                }
                            }
                        }
                        1 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                b.state = 2;
                                b.state_t = 0.9;
                                audio.sfx("rocket");
                            }
                        }
                        2 => {
                            b.vx = b.charge_dir * if enraged { 520.0 } else { 430.0 };
                            if b.contact_cd <= 0.0 {
                                for (pi2, px, py) in player_pts(&self.players) {
                                    if (px - b.x).abs() < 34.0 && (py - b.y).abs() < 64.0 {
                                        self.hurt_player(pi2, 18.0, b.x, audio);
                                        b.contact_cd = 0.5;
                                    }
                                }
                            }
                            let hit_wall = (b.charge_dir < 0.0 && b.x <= ax + 34.0 + b.w * 0.5) || (b.charge_dir > 0.0 && b.x >= ax + VIEW_W - 34.0 - b.w * 0.5);
                            if hit_wall || b.state_t <= 0.0 {
                                b.state = 5;
                                b.state_t = if enraged { 0.8 } else { 1.1 };
                                b.vx = 0.0;
                                self.shake = 8.0;
                                audio.sfx("land");
                            }
                        }
                        3 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                b.state = 4;
                                b.vy = -430.0;
                                b.vx = clampf(dx / 0.8, -180.0, 180.0);
                                b.on_ground = false;
                                audio.sfx("jump");
                            }
                        }
                        4 => {
                            b.vy += 1500.0 * dt;
                            b.x += b.vx * dt;
                            b.y += b.vy * dt;
                            b.x = clampf(b.x, ax + 30.0 + b.w * 0.5, ax + VIEW_W - 30.0 - b.w * 0.5);
                            if b.y >= GY && b.vy >= 0.0 {
                                b.y = GY;
                                b.vy = 0.0;
                                b.on_ground = true;
                                b.vx = 0.0;
                                self.shake = 11.0;
                                audio.sfx("explosion");
                                self.spawn_ebullet(b.x - 20.0, GY - 7.0, -260.0, 0.0, 14.0, EBKind::Wave, 0xFF7A1A, 8.0);
                                self.spawn_ebullet(b.x + 20.0, GY - 7.0, 260.0, 0.0, 14.0, EBKind::Wave, 0xFF7A1A, 8.0);
                                if adx < 70.0 {
                                    self.hurt_player(pi, 16.0, b.x, audio);
                                }
                                b.state = 0;
                                b.timer = if enraged { 0.55 } else { 0.9 };
                            }
                        }
                        5 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                b.state = 0;
                                b.timer = 0.7;
                            }
                        }
                        6 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                b.state = 7;
                                b.state_t = 0.2;
                                if adx < 58.0 {
                                    self.hurt_player(pi, 16.0, b.x, audio);
                                }
                            }
                        }
                        _ => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                b.state = 0;
                                b.timer = 0.8;
                            }
                        }
                    }
                    b.x += b.vx * dt;
                    b.x = clampf(b.x, ax + 24.0 + b.w * 0.5, ax + VIEW_W - 24.0 - b.w * 0.5);
                }
            }
            BossKind::Sniper => {
                let perches = [ax + 85.0, ax + 240.0, ax + 395.0];
                if let Some((_pi, tx, ty)) = target {
                    b.facing = if tx >= b.x { 1 } else { -1 };
                    match b.state {
                        0 => {
                            b.invuln = b.invuln.max(0.05);
                            if b.state_t <= 0.0 {
                                b.state = 1;
                                b.state_t = if enraged { 0.55 } else { 0.75 };
                                b.burst = if enraged { 5 } else { 3 };
                            }
                        }
                        1 => {
                            if b.state_t <= 0.0 {
                                b.state = 2;
                                b.state_t = 0.0;
                            }
                        }
                        2 => {
                            if b.state_t <= 0.0 {
                                b.state_t = 0.16;
                                b.muzzle = 0.08;
                                let ox = b.x + b.facing as f32 * 12.0;
                                let oy = b.y - 20.0;
                                let (vx, vy) = aim_vec(ox, oy, tx, ty - 18.0, 500.0);
                                self.spawn_ebullet(ox, oy, vx, vy, 14.0, EBKind::Bullet, 0xFF3D3D, 3.5);
                                audio.sfx("laser");
                                b.burst -= 1;
                                if b.burst <= 0 {
                                    b.state = 3;
                                    b.state_t = 0.2;
                                    b.burst = 2;
                                }
                            }
                        }
                        3 => {
                            if b.state_t <= 0.0 {
                                b.state_t = 0.3;
                                b.muzzle = 0.08;
                                let ox = b.x + b.facing as f32 * 10.0;
                                let oy = b.y - 26.0;
                                let g = 900.0f32;
                                let tf = 0.8f32;
                                let vx = (tx - ox) / tf;
                                let vy = ((ty - 8.0 - oy) - 0.5 * g * tf * tf) / tf;
                                let mut eb = EBullet::new(ox, oy, vx, vy, 14.0, EBKind::Grenade, 0xFF7A1A, 5.0);
                                eb.gravity = g;
                                eb.fuse = 1.2;
                                eb.radius = 38.0;
                                self.ebullets.push(eb);
                                audio.sfx("rocket");
                                b.burst -= 1;
                                if b.burst <= 0 {
                                    b.state = 4;
                                    b.state_t = 0.25;
                                    b.invuln = 0.3;
                                    let cur = perches.iter().position(|px| (px - b.x).abs() < 10.0).unwrap_or(0);
                                    let mut next = (cur + 1 + self.rng.pick(2)) % 3;
                                    if next == cur {
                                        next = (cur + 1) % 3;
                                    }
                                    for k in 0..8 {
                                        let a = k as f32 * 0.785;
                                        self.particles.push(Particle { x: b.x, y: b.y - 20.0, vx: a.cos() * 70.0, vy: a.sin() * 70.0, life: 0.35, max_life: 0.35, size: 3.0, color: 0xB967FF, grav: 0.0 });
                                    }
                                    b.x = perches[next];
                                    b.y = 140.0;
                                    if enraged && !b.summoned {
                                        b.summoned = true;
                                        self.spawn_enemy(EnemyKind::Drone, ax + 120.0, Some(100.0));
                                        self.spawn_enemy(EnemyKind::Drone, ax + 360.0, Some(100.0));
                                    }
                                }
                            }
                        }
                        _ => {
                            if b.state_t <= 0.0 {
                                b.state = 0;
                                b.state_t = if enraged { 0.35 } else { 0.55 };
                            }
                        }
                    }
                }
            }
            BossKind::Train => {
                b.y = GY;
                match b.state {
                    0 => {
                        let home = ax + 370.0;
                        b.x = move_towards(b.x, home, 220.0 * dt);
                        if (b.x - home).abs() < 2.0 {
                            b.state = 1;
                            b.state_t = if enraged { 0.45 } else { 0.7 };
                            audio.sfx("boss_warn");
                        }
                    }
                    1 => {
                        if b.state_t <= 0.0 {
                            b.charge_dir = if self.rng.chance(0.5) { -1.0 } else { 1.0 };
                            if b.charge_dir < 0.0 {
                                b.x = ax + VIEW_W + 70.0;
                            } else {
                                b.x = ax - 70.0;
                            }
                            b.state = 2;
                            b.state_t = 1.25;
                            audio.sfx("rocket");
                        }
                    }
                    2 => {
                        let sp = if enraged { 640.0 } else { 520.0 };
                        b.x += b.charge_dir * sp * dt;
                        b.facing = if b.charge_dir < 0.0 { -1 } else { 1 };
                        if b.contact_cd <= 0.0 {
                            for (pi, px, py) in player_pts(&self.players) {
                                if (px - b.x).abs() < 52.0 && py > GY - 34.0 {
                                    self.hurt_player(pi, 20.0, b.x, audio);
                                    b.contact_cd = 0.5;
                                }
                            }
                        }
                        let done = (b.charge_dir < 0.0 && b.x < ax - 80.0) || (b.charge_dir > 0.0 && b.x > ax + VIEW_W + 80.0);
                        if done || b.state_t <= 0.0 {
                            b.x = ax + 370.0;
                            b.state = 3;
                            b.state_t = 0.45;
                        }
                    }
                    _ => {
                        if b.state_t <= 0.0 {
                            if let Some((_pi, tx, _ty)) = target {
                                let n = if enraged { 5 } else { 3 };
                                for k in 0..n {
                                    let off = (k as f32 - (n as f32 - 1.0) * 0.5) * 34.0;
                                    let mx = clampf(tx + off, ax + 14.0, ax + VIEW_W - 14.0);
                                    self.markers.push(Marker { x: mx, y: 0.0, w: 10.0, h: GY, t: 0.0, delay: 0.55, radius: 10.0, dmg: 12.0, kind: 1 });
                                }
                                audio.sfx("boss_warn");
                            }
                            b.state = 1;
                            b.state_t = if enraged { 0.35 } else { 0.6 };
                        }
                    }
                }
                b.x = clampf(b.x, ax - 100.0, ax + VIEW_W + 100.0);
            }
            BossKind::Mech => {
                b.y = GY;
                if let Some((_pi, tx, ty)) = target {
                    let dx = tx - b.x;
                    let adx = dx.abs();
                    b.facing = if dx >= 0.0 { 1 } else { -1 };
                    match b.state {
                        0 => {
                            if b.timer > 0.45 {
                                b.invuln = b.invuln.max(0.05);
                            }
                            b.vx = if adx > 210.0 { b.facing as f32 * 46.0 } else if adx < 120.0 { -b.facing as f32 * 36.0 } else { 0.0 };
                            if b.timer <= 0.0 {
                                b.vx = 0.0;
                                let atk = b.attack_i % 3;
                                b.attack_i += 1;
                                match atk {
                                    0 => {
                                        b.state = 10;
                                        b.state_t = 0.35;
                                    }
                                    1 => {
                                        b.state = 11;
                                        b.state_t = 0.3;
                                    }
                                    _ => {
                                        b.state = 12;
                                        b.state_t = 0.6;
                                    }
                                }
                            }
                        }
                        10 => {
                            if b.state_t <= 0.0 {
                                let ox = b.x + b.facing as f32 * 30.0;
                                let oy = b.y - 48.0;
                                let base = ((ty - 18.0) - oy).atan2(tx - ox);
                                let n = if enraged { 7 } else { 5 };
                                for k in 0..n {
                                    let ang = base + (k as f32 - (n as f32 - 1.0) * 0.5) * 0.16;
                                    self.spawn_ebullet(ox, oy, ang.cos() * 255.0, ang.sin() * 255.0, 10.0, EBKind::Bullet, 0xFF7A1A, 3.0);
                                }
                                audio.sfx("spread");
                                b.state = 0;
                                b.timer = if enraged { 0.7 } else { 1.0 };
                            }
                        }
                        11 => {
                            if b.state_t <= 0.0 {
                                let n = if enraged { 4 } else { 3 };
                                for k in 0..n {
                                    let off = (k as f32 - (n as f32 - 1.0) * 0.5) * 52.0;
                                    let mx = clampf(tx + off, ax + 16.0, ax + VIEW_W - 16.0);
                                    self.markers.push(Marker { x: mx, y: GY - 4.0, w: 0.0, h: 0.0, t: 0.0, delay: 0.8, radius: 32.0, dmg: 16.0, kind: 0 });
                                }
                                audio.sfx("rocket");
                                b.state = 0;
                                b.timer = if enraged { 0.75 } else { 1.05 };
                            }
                        }
                        12 => {
                            if b.state_t <= 0.0 {
                                self.beams.push(Beam { x: ax + 4.0, y: GY - 14.0, w: VIEW_W - 8.0, h: 10.0, t: 0.0, telegraph: 0.55, active: 1.0, dmg: 16.0 });
                                b.state = 13;
                                b.state_t = 1.6;
                                audio.sfx("laser");
                            }
                        }
                        13 => {
                            if b.state_t <= 0.0 {
                                self.beams.push(Beam { x: ax + 4.0, y: GY - 36.0, w: VIEW_W - 8.0, h: 12.0, t: 0.0, telegraph: 0.45, active: 1.0, dmg: 16.0 });
                                b.state = 0;
                                b.timer = if enraged { 0.8 } else { 1.1 };
                                audio.sfx("laser");
                            }
                        }
                        _ => {
                            b.state = 0;
                            b.timer = 0.8;
                        }
                    }
                    b.x += b.vx * dt;
                    b.x = clampf(b.x, ax + 40.0 + b.w * 0.5, ax + VIEW_W - 40.0 - b.w * 0.5);
                }
            }
            BossKind::Reaper => {
                b.y = GY;
                if let Some((_pi, tx, _ty)) = target {
                    let dx = tx - b.x;
                    b.facing = if dx >= 0.0 { 1 } else { -1 };
                    match b.state {
                        0 => {
                            b.vx = 0.0;
                            if b.timer <= 0.0 {
                                let atk = b.attack_i % 4;
                                b.attack_i += 1;
                                match atk {
                                    0 => {
                                        b.state = 10;
                                        b.state_t = 0.45;
                                        b.charge_dir = b.facing as f32;
                                    }
                                    1 => {
                                        b.state = 11;
                                        b.state_t = 0.3;
                                    }
                                    2 => {
                                        b.state = 12;
                                        b.state_t = 0.25;
                                    }
                                    _ => {
                                        b.state = 13;
                                        b.state_t = 0.3;
                                    }
                                }
                            }
                        }
                        10 => {
                            if b.state_t <= 0.0 {
                                b.state = 14;
                                b.state_t = 1.3;
                                audio.sfx("rocket");
                            }
                        }
                        14 => {
                            b.vx = b.charge_dir * if enraged { 680.0 } else { 580.0 };
                            if b.contact_cd <= 0.0 {
                                for (pi, px, py) in player_pts(&self.players) {
                                    if (px - b.x).abs() < 42.0 && py > GY - 36.0 {
                                        self.hurt_player(pi, 18.0, b.x, audio);
                                        b.contact_cd = 0.5;
                                    }
                                }
                            }
                            let hit_wall = (b.charge_dir < 0.0 && b.x <= ax + 40.0 + b.w * 0.5) || (b.charge_dir > 0.0 && b.x >= ax + VIEW_W - 40.0 - b.w * 0.5);
                            if hit_wall || b.state_t <= 0.0 {
                                b.state = 11;
                                b.state_t = 0.3;
                                if hit_wall {
                                    self.shake = 8.0;
                                    audio.sfx("land");
                                }
                            }
                        }
                        11 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                let n = if enraged { 4 } else { 3 };
                                for k in 0..n {
                                    let off = (k as f32 - (n as f32 - 1.0) * 0.5) * 42.0;
                                    let mx = clampf(b.x + off, ax + 20.0, ax + VIEW_W - 20.0);
                                    let mut eb = EBullet::new(mx, GY - 6.0, 0.0, 0.0, 16.0, EBKind::Mine, 0xFF3D5A, 5.0);
                                    eb.life = 4.0;
                                    eb.fuse = 4.0;
                                    eb.radius = 36.0;
                                    self.ebullets.push(eb);
                                }
                                audio.sfx("crate");
                                b.state = 0;
                                b.timer = if enraged { 0.55 } else { 0.8 };
                            }
                        }
                        12 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                let mut e1 = EBullet::new(b.x - 20.0, GY - 10.0, -235.0, 0.0, 14.0, EBKind::Saw, 0xFFD23F, 10.0);
                                e1.life = 5.0;
                                let mut e2 = EBullet::new(b.x + 20.0, GY - 10.0, 235.0, 0.0, 14.0, EBKind::Saw, 0xFFD23F, 10.0);
                                e2.life = 5.0;
                                self.ebullets.push(e1);
                                self.ebullets.push(e2);
                                audio.sfx("spread");
                                b.state = 0;
                                b.timer = if enraged { 0.55 } else { 0.8 };
                            }
                        }
                        13 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                let ox = b.x + b.facing as f32 * 40.0;
                                let oy = b.y - 22.0;
                                let base = if b.facing > 0 { 0.0 } else { std::f32::consts::PI };
                                for k in 0..3 {
                                    let ang = base + (k as f32 - 1.0) * 0.18;
                                    self.spawn_ebullet(ox, oy, ang.cos() * 300.0, ang.sin() * 300.0, 10.0, EBKind::Bullet, 0xFF7A1A, 4.0);
                                }
                                audio.sfx("flame");
                                b.state = 0;
                                b.timer = if enraged { 0.55 } else { 0.8 };
                            }
                        }
                        _ => {
                            b.state = 0;
                            b.timer = 0.7;
                        }
                    }
                    b.x += b.vx * dt;
                    b.x = clampf(b.x, ax + 34.0 + b.w * 0.5, ax + VIEW_W - 34.0 - b.w * 0.5);
                }
            }
            BossKind::Frost => {
                b.base_y = GY - 12.0;
                b.y = b.base_y + (t * 3.0).sin() * 4.0;
                if let Some((_pi, tx, ty)) = target {
                    let dx = tx - b.x;
                    b.facing = if dx >= 0.0 { 1 } else { -1 };
                    match b.state {
                        0 => {
                            b.vx = clampf(dx * 1.5, -70.0, 70.0);
                            if b.timer <= 0.0 {
                                let atk = b.attack_i % 3;
                                b.attack_i += 1;
                                match atk {
                                    0 => {
                                        b.state = 10;
                                        b.state_t = 0.35;
                                    }
                                    1 => {
                                        b.state = 11;
                                        b.state_t = 0.3;
                                    }
                                    _ => {
                                        b.state = 12;
                                        b.state_t = 0.35;
                                        b.charge_dir = b.facing as f32;
                                    }
                                }
                            }
                        }
                        10 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                let ox = b.x + b.facing as f32 * 12.0;
                                let oy = b.y - 30.0;
                                let base = ((ty - 18.0) - oy).atan2(tx - ox);
                                let n = if enraged { 7 } else { 5 };
                                for k in 0..n {
                                    let ang = base + (k as f32 - (n as f32 - 1.0) * 0.5) * 0.18;
                                    self.spawn_ebullet(ox, oy, ang.cos() * 260.0, ang.sin() * 260.0, 12.0, EBKind::Bullet, 0x9AD0FF, 3.5);
                                }
                                audio.sfx("spread");
                                b.state = 0;
                                b.timer = if enraged { 0.6 } else { 0.95 };
                            }
                        }
                        11 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                let n = if enraged { 8 } else { 5 };
                                for k in 0..n {
                                    let mx = ax + 24.0 + self.rng.next() * (VIEW_W - 48.0);
                                    self.markers.push(Marker { x: mx, y: 0.0, w: 10.0, h: GY, t: 0.0, delay: 0.65 + k as f32 * 0.06, radius: 10.0, dmg: 12.0, kind: 1 });
                                }
                                audio.sfx("boss_warn");
                                b.state = 0;
                                b.timer = if enraged { 0.6 } else { 0.95 };
                            }
                        }
                        12 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                b.state = 13;
                                b.state_t = 0.8;
                                audio.sfx("rocket");
                            }
                        }
                        13 => {
                            b.vx = b.charge_dir * if enraged { 560.0 } else { 480.0 };
                            if b.contact_cd <= 0.0 {
                                for (pi, px, py) in player_pts(&self.players) {
                                    if (px - b.x).abs() < 26.0 && (py - 16.0 - (b.y - 20.0)).abs() < 34.0 {
                                        self.hurt_player(pi, 16.0, b.x, audio);
                                        b.contact_cd = 0.5;
                                    }
                                }
                            }
                            let hit_wall = (b.charge_dir < 0.0 && b.x <= ax + 34.0 + b.w * 0.5) || (b.charge_dir > 0.0 && b.x >= ax + VIEW_W - 34.0 - b.w * 0.5);
                            if hit_wall || b.state_t <= 0.0 {
                                b.vx = 0.0;
                                b.state = 0;
                                b.timer = if enraged { 0.5 } else { 0.85 };
                            }
                        }
                        _ => {
                            b.state = 0;
                            b.timer = 0.8;
                        }
                    }
                    b.x += b.vx * dt;
                    b.x = clampf(b.x, ax + 30.0 + b.w * 0.5, ax + VIEW_W - 30.0 - b.w * 0.5);
                }
            }
            BossKind::Crusher => {
                b.y = GY;
                if let Some((_pi, tx, _ty)) = target {
                    let dx = tx - b.x;
                    b.facing = if dx >= 0.0 { 1 } else { -1 };
                    match b.state {
                        0 => {
                            b.vx = if dx.abs() > 160.0 {
                                b.facing as f32 * 34.0
                            } else if dx.abs() < 110.0 {
                                -b.facing as f32 * 28.0
                            } else {
                                0.0
                            };
                            if b.timer <= 0.0 {
                                b.vx = 0.0;
                                let atk = b.attack_i % 3;
                                b.attack_i += 1;
                                match atk {
                                    0 => {
                                        b.state = 10;
                                        b.state_t = 0.25;
                                    }
                                    1 => {
                                        b.state = 11;
                                        b.state_t = 0.25;
                                    }
                                    _ => {
                                        b.state = 12;
                                        b.state_t = 0.25;
                                    }
                                }
                            }
                        }
                        10 => {
                            if b.state_t <= 0.0 {
                                let n = if enraged { 5 } else { 3 };
                                for k in 0..n {
                                    let off = if k == 0 {
                                        0.0
                                    } else if k % 2 == 1 {
                                        -44.0 * ((k + 1) / 2) as f32
                                    } else {
                                        44.0 * (k / 2) as f32
                                    };
                                    let mx = clampf(tx + off, ax + 20.0, ax + VIEW_W - 20.0);
                                    self.markers.push(Marker { x: mx, y: GY - 4.0, w: 0.0, h: 0.0, t: 0.0, delay: 0.8, radius: 28.0, dmg: 20.0, kind: 0 });
                                }
                                audio.sfx("boss_warn");
                                b.state = 0;
                                b.timer = if enraged { 0.7 } else { 1.05 };
                            }
                        }
                        11 => {
                            if b.state_t <= 0.0 {
                                let mut e1 = EBullet::new(b.x - 30.0, GY - 10.0, -235.0, 0.0, 14.0, EBKind::Saw, 0xFFD23F, 10.0);
                                e1.life = 5.5;
                                let mut e2 = EBullet::new(b.x + 30.0, GY - 10.0, 235.0, 0.0, 14.0, EBKind::Saw, 0xFFD23F, 10.0);
                                e2.life = 5.5;
                                self.ebullets.push(e1);
                                self.ebullets.push(e2);
                                if enraged {
                                    let mut e3 = EBullet::new(b.x, GY - 10.0, if b.facing > 0 { 260.0 } else { -260.0 }, 0.0, 14.0, EBKind::Saw, 0xFF7A1A, 10.0);
                                    e3.life = 5.0;
                                    self.ebullets.push(e3);
                                }
                                audio.sfx("spread");
                                b.state = 0;
                                b.timer = if enraged { 0.7 } else { 1.05 };
                            }
                        }
                        12 => {
                            if b.state_t <= 0.0 {
                                let n = if enraged { 6 } else { 4 };
                                for k in 0..n {
                                    let mx = clampf(tx + (self.rng.next() - 0.5) * 150.0, ax + 20.0, ax + VIEW_W - 20.0);
                                    self.markers.push(Marker { x: mx, y: GY - 4.0, w: 0.0, h: 0.0, t: 0.0, delay: 0.75 + k as f32 * 0.08, radius: 24.0, dmg: 14.0, kind: 0 });
                                }
                                audio.sfx("boss_warn");
                                b.state = 0;
                                b.timer = if enraged { 0.7 } else { 1.05 };
                            }
                        }
                        _ => {
                            b.state = 0;
                            b.timer = 0.9;
                        }
                    }
                    b.x += b.vx * dt;
                    b.x = clampf(b.x, ax + 30.0 + b.w * 0.5, ax + VIEW_W - 30.0 - b.w * 0.5);
                }
            }
            BossKind::Mutant => {
                b.y = GY;
                if let Some((pi, tx, ty)) = target {
                    let dx = tx - b.x;
                    let adx = dx.abs();
                    b.facing = if dx >= 0.0 { 1 } else { -1 };
                    if !b.summoned && b.hp < b.max_hp * 0.66 {
                        b.summoned = true;
                        self.spawn_enemy(EnemyKind::Mutant, ax + 70.0, None);
                        self.spawn_enemy(EnemyKind::Mutant, ax + 400.0, None);
                        self.toast("ALFA MUTANTE LLAMA A LA CAMADA", 0x7DFF6B);
                    }
                    if !b.summoned2 && b.hp < b.max_hp * 0.33 {
                        b.summoned2 = true;
                        self.spawn_enemy(EnemyKind::Mutant, ax + 80.0, None);
                        self.spawn_enemy(EnemyKind::Kamikaze, ax + 390.0, None);
                        self.toast("ALFA MUTANTE: FURIA TOXICA", 0x7DFF6B);
                    }
                    match b.state {
                        0 => {
                            b.vx = if adx > 70.0 { b.facing as f32 * if enraged { 100.0 } else { 74.0 } } else { 0.0 };
                            if b.timer <= 0.0 {
                                let atk = b.attack_i % 3;
                                b.attack_i += 1;
                                if atk == 1 {
                                    b.state = 11;
                                    b.state_t = 0.35;
                                    b.vx = 0.0;
                                } else {
                                    b.state = 10;
                                    b.state_t = 0.3;
                                    b.vx = 0.0;
                                }
                            }
                        }
                        10 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                b.state = 12;
                                b.vy = -520.0;
                                b.vx = clampf(dx / 0.75, -300.0, 300.0);
                                b.on_ground = false;
                                audio.sfx("jump");
                            }
                        }
                        12 => {
                            b.vy += 1500.0 * dt;
                            b.x += b.vx * dt;
                            b.y += b.vy * dt;
                            b.x = clampf(b.x, ax + 30.0 + b.w * 0.5, ax + VIEW_W - 30.0 - b.w * 0.5);
                            if b.contact_cd <= 0.0 && adx < 40.0 && (ty - b.y).abs() < 60.0 {
                                self.hurt_player(pi, 16.0, b.x, audio);
                                b.contact_cd = 0.6;
                            }
                            if b.y >= GY && b.vy >= 0.0 {
                                b.y = GY;
                                b.vy = 0.0;
                                b.vx = 0.0;
                                b.on_ground = true;
                                self.shake = 10.0;
                                audio.sfx("explosion");
                                self.spawn_ebullet(b.x - 24.0, GY - 7.0, -270.0, 0.0, 14.0, EBKind::Wave, 0x7DFF6B, 8.0);
                                self.spawn_ebullet(b.x + 24.0, GY - 7.0, 270.0, 0.0, 14.0, EBKind::Wave, 0x7DFF6B, 8.0);
                                if adx < 66.0 {
                                    self.hurt_player(pi, 16.0, b.x, audio);
                                }
                                b.state = 0;
                                b.timer = if enraged { 0.4 } else { 0.7 };
                            }
                        }
                        11 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                let n = if enraged { 5 } else { 3 };
                                for k in 0..n {
                                    let ox = b.x + b.facing as f32 * 20.0;
                                    let oy = b.y - 46.0;
                                    let tx2 = tx + (k as f32 - (n as f32 - 1.0) * 0.5) * 46.0;
                                    let g = 850.0f32;
                                    let tf = 0.75f32;
                                    let vx = (tx2 - ox) / tf;
                                    let vy = ((GY - 6.0 - oy) - 0.5 * g * tf * tf) / tf;
                                    let mut eb = EBullet::new(ox, oy, vx, vy, 10.0, EBKind::Acid, 0x7DFF6B, 4.0);
                                    eb.gravity = g;
                                    eb.life = 2.0;
                                    self.ebullets.push(eb);
                                }
                                audio.sfx("spread");
                                b.state = 0;
                                b.timer = if enraged { 0.45 } else { 0.8 };
                            }
                        }
                        _ => {
                            b.state = 0;
                            b.timer = 0.7;
                        }
                    }
                    b.x += b.vx * dt;
                    b.x = clampf(b.x, ax + 28.0 + b.w * 0.5, ax + VIEW_W - 28.0 - b.w * 0.5);
                }
            }
            BossKind::Warden => {
                if let Some((_pi, tx, _ty)) = target {
                    let dx = tx - b.x;
                    b.facing = if dx >= 0.0 { 1 } else { -1 };
                    b.base_y = 176.0;
                    match b.state {
                        0 => {
                            let desired_y = b.base_y + (t * 1.4).sin() * 34.0;
                            b.y += (desired_y - b.y) * (dt * 4.0).min(1.0);
                            b.vx = clampf(dx * 1.2, -80.0, 80.0);
                            if b.timer <= 0.0 {
                                let atk = b.attack_i % 3;
                                b.attack_i += 1;
                                match atk {
                                    0 => {
                                        b.state = 10;
                                        b.state_t = 0.3;
                                    }
                                    1 => {
                                        b.state = 11;
                                        b.state_t = 0.45;
                                    }
                                    _ => {
                                        b.state = 12;
                                        b.state_t = 0.1;
                                        b.burst = if enraged { 18 } else { 13 };
                                    }
                                }
                            }
                        }
                        10 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                let n = if enraged { 14 } else { 10 };
                                for k in 0..n {
                                    let ang = b.ring_angle + k as f32 * std::f32::consts::TAU / n as f32;
                                    self.spawn_ebullet(b.x, b.y - 30.0, ang.cos() * 190.0, ang.sin() * 190.0, 10.0, EBKind::Orb, 0xB967FF, 3.5);
                                }
                                b.ring_angle += 0.35;
                                audio.sfx("spread");
                                b.state = 0;
                                b.timer = if enraged { 0.55 } else { 0.85 };
                                self.boss_teleport(&mut b, false);
                            }
                        }
                        11 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                let n = if enraged { 5 } else { 3 };
                                for k in 0..n {
                                    let off = (k as f32 - (n as f32 - 1.0) * 0.5) * 46.0;
                                    let mx = clampf(tx + off, ax + 16.0, ax + VIEW_W - 16.0);
                                    self.beams.push(Beam { x: mx - 7.0, y: 0.0, w: 14.0, h: GY + 10.0, t: 0.0, telegraph: 0.75, active: 0.32, dmg: 20.0 });
                                }
                                audio.sfx("laser");
                                b.state = 0;
                                b.timer = if enraged { 0.55 } else { 0.85 };
                            }
                        }
                        12 => {
                            b.vx = 0.0;
                            if b.state_t <= 0.0 {
                                b.state_t = 0.1;
                                for k in 0..2 {
                                    let ang = b.ring_angle + k as f32 * std::f32::consts::PI;
                                    self.spawn_ebullet(b.x, b.y - 30.0, ang.cos() * 200.0, ang.sin() * 200.0, 10.0, EBKind::Orb, 0x2DE2E6, 3.5);
                                }
                                b.ring_angle += 0.42;
                                b.burst -= 1;
                                if b.burst <= 0 {
                                    b.state = 0;
                                    b.timer = if enraged { 0.5 } else { 0.8 };
                                    self.boss_teleport(&mut b, false);
                                }
                            }
                        }
                        _ => {
                            b.state = 0;
                            b.timer = 0.8;
                        }
                    }
                    b.x += b.vx * dt;
                    b.x = clampf(b.x, ax + 40.0 + b.w * 0.5, ax + VIEW_W - 40.0 - b.w * 0.5);
                }
            }
            BossKind::Kingpin => {
                if b.phase == 1 && b.hp <= b.max_hp * 0.66 {
                    b.phase = 2;
                    b.state = 20;
                    b.state_t = 1.4;
                    b.invuln = 1.8;
                    b.vx = 0.0;
                    self.shake = 14.0;
                    audio.sfx("boss_die");
                    self.toast("FASE 2: ARMADURA MECANICA", 0xFFD23F);
                    self.ebullets.clear();
                } else if b.phase == 2 && b.hp <= b.max_hp * 0.33 {
                    b.phase = 3;
                    b.state = 20;
                    b.state_t = 1.4;
                    b.invuln = 1.8;
                    b.vx = 0.0;
                    b.vy = 0.0;
                    self.shake = 16.0;
                    audio.sfx("boss_die");
                    self.toast("FASE 3: FURIA DEL ASFALTO", 0xFF3D5A);
                    self.ebullets.clear();
                    self.beams.clear();
                }
                match b.phase {
                    1 => {
                        b.y = GY;
                        if let Some((pi, tx, ty)) = target {
                            let dx = tx - b.x;
                            let adx = dx.abs();
                            b.facing = if dx >= 0.0 { 1 } else { -1 };
                            match b.state {
                                20 => {
                                    b.vx = 0.0;
                                    if b.state_t <= 0.0 {
                                        b.state = 0;
                                        b.timer = 0.5;
                                    }
                                }
                                0 => {
                                    b.vx = if adx > 80.0 { b.facing as f32 * 82.0 } else { 0.0 };
                                    if b.timer <= 0.0 {
                                        b.vx = 0.0;
                                        let atk = b.attack_i % 3;
                                        b.attack_i += 1;
                                        match atk {
                                            0 => {
                                                b.state = 10;
                                                b.state_t = 0.3;
                                            }
                                            1 => {
                                                b.state = 11;
                                                b.state_t = 0.35;
                                                b.charge_dir = b.facing as f32;
                                            }
                                            _ => {
                                                b.state = 12;
                                                b.state_t = 0.35;
                                            }
                                        }
                                    }
                                }
                                10 => {
                                    b.vx = 0.0;
                                    if b.state_t <= 0.0 {
                                        let ox = b.x + b.facing as f32 * 18.0;
                                        let oy = b.y - 40.0;
                                        let base = ((ty - 18.0) - oy).atan2(tx - ox);
                                        for k in 0..5 {
                                            let ang = base + (k as f32 - 2.0) * 0.14;
                                            self.spawn_ebullet(ox, oy, ang.cos() * 300.0, ang.sin() * 300.0, 12.0, EBKind::Bullet, 0xFFD23F, 3.5);
                                        }
                                        audio.sfx("spread");
                                        b.state = 0;
                                        b.timer = 0.65;
                                    }
                                }
                                11 => {
                                    b.vx = 0.0;
                                    if b.state_t <= 0.0 {
                                        b.state = 13;
                                        b.state_t = 0.8;
                                        audio.sfx("rocket");
                                    }
                                }
                                13 => {
                                    b.vx = b.charge_dir * 470.0;
                                    if b.contact_cd <= 0.0 {
                                        for (pi2, px, py) in player_pts(&self.players) {
                                            if (px - b.x).abs() < 34.0 && (py - b.y).abs() < 72.0 {
                                                self.hurt_player(pi2, 18.0, b.x, audio);
                                                b.contact_cd = 0.5;
                                            }
                                        }
                                    }
                                    let hit_wall = (b.charge_dir < 0.0 && b.x <= ax + 34.0 + b.w * 0.5) || (b.charge_dir > 0.0 && b.x >= ax + VIEW_W - 34.0 - b.w * 0.5);
                                    if hit_wall || b.state_t <= 0.0 {
                                        b.vx = 0.0;
                                        b.state = 0;
                                        b.timer = 0.65;
                                        if hit_wall {
                                            self.shake = 8.0;
                                            audio.sfx("land");
                                        }
                                    }
                                }
                                12 => {
                                    b.vx = 0.0;
                                    if b.state_t <= 0.0 {
                                        b.state = 14;
                                        b.vy = -430.0;
                                        b.vx = clampf(dx / 0.8, -190.0, 190.0);
                                        b.on_ground = false;
                                        audio.sfx("jump");
                                    }
                                }
                                14 => {
                                    b.vy += 1500.0 * dt;
                                    b.x += b.vx * dt;
                                    b.y += b.vy * dt;
                                    b.x = clampf(b.x, ax + 30.0 + b.w * 0.5, ax + VIEW_W - 30.0 - b.w * 0.5);
                                    if b.y >= GY && b.vy >= 0.0 {
                                        b.y = GY;
                                        b.vy = 0.0;
                                        b.vx = 0.0;
                                        b.on_ground = true;
                                        self.shake = 11.0;
                                        audio.sfx("explosion");
                                        self.spawn_ebullet(b.x - 20.0, GY - 7.0, -280.0, 0.0, 14.0, EBKind::Wave, 0xFFD23F, 8.0);
                                        self.spawn_ebullet(b.x + 20.0, GY - 7.0, 280.0, 0.0, 14.0, EBKind::Wave, 0xFFD23F, 8.0);
                                        if adx < 70.0 {
                                            self.hurt_player(pi, 18.0, b.x, audio);
                                        }
                                        b.state = 0;
                                        b.timer = 0.6;
                                    }
                                }
                                _ => {
                                    b.state = 0;
                                    b.timer = 0.7;
                                }
                            }
                            b.x += b.vx * dt;
                            b.x = clampf(b.x, ax + 30.0 + b.w * 0.5, ax + VIEW_W - 30.0 - b.w * 0.5);
                        }
                    }
                    2 => {
                        b.y = GY;
                        if let Some((_pi, tx, ty)) = target {
                            let dx = tx - b.x;
                            b.facing = if dx >= 0.0 { 1 } else { -1 };
                            match b.state {
                                20 => {
                                    b.vx = 0.0;
                                    if b.state_t <= 0.0 {
                                        b.state = 0;
                                        b.timer = 0.5;
                                    }
                                }
                                0 => {
                                    b.vx = if dx.abs() > 190.0 {
                                        b.facing as f32 * 50.0
                                    } else if dx.abs() < 110.0 {
                                        -b.facing as f32 * 36.0
                                    } else {
                                        0.0
                                    };
                                    if b.timer <= 0.0 {
                                        b.vx = 0.0;
                                        let atk = b.attack_i % 3;
                                        b.attack_i += 1;
                                        match atk {
                                            0 => {
                                                b.state = 21;
                                                b.state_t = 0.3;
                                            }
                                            1 => {
                                                b.state = 22;
                                                b.state_t = 0.5;
                                            }
                                            _ => {
                                                b.state = 23;
                                                b.state_t = 0.3;
                                            }
                                        }
                                    }
                                }
                                21 => {
                                    if b.state_t <= 0.0 {
                                        for k in 0..4 {
                                            let off = (k as f32 - 1.5) * 48.0;
                                            let mx = clampf(tx + off, ax + 16.0, ax + VIEW_W - 16.0);
                                            self.markers.push(Marker { x: mx, y: GY - 4.0, w: 0.0, h: 0.0, t: 0.0, delay: 0.8, radius: 32.0, dmg: 16.0, kind: 0 });
                                        }
                                        audio.sfx("rocket");
                                        b.state = 0;
                                        b.timer = 0.7;
                                    }
                                }
                                22 => {
                                    if b.state_t <= 0.0 {
                                        self.beams.push(Beam { x: ax + 4.0, y: GY - 14.0, w: VIEW_W - 8.0, h: 10.0, t: 0.0, telegraph: 0.5, active: 1.0, dmg: 16.0 });
                                        b.state = 24;
                                        b.state_t = 1.55;
                                        audio.sfx("laser");
                                    }
                                }
                                24 => {
                                    b.vx = 0.0;
                                    if b.state_t <= 0.0 {
                                        self.beams.push(Beam { x: ax + 4.0, y: GY - 36.0, w: VIEW_W - 8.0, h: 12.0, t: 0.0, telegraph: 0.45, active: 1.0, dmg: 16.0 });
                                        b.state = 0;
                                        b.timer = 0.75;
                                        audio.sfx("laser");
                                    }
                                }
                                23 => {
                                    b.vx = 0.0;
                                    if b.state_t <= 0.0 {
                                        self.spawn_ebullet(b.x - 24.0, GY - 7.0, -280.0, 0.0, 14.0, EBKind::Wave, 0xFF3D5A, 8.0);
                                        self.spawn_ebullet(b.x + 24.0, GY - 7.0, 280.0, 0.0, 14.0, EBKind::Wave, 0xFF3D5A, 8.0);
                                        self.shake = 8.0;
                                        audio.sfx("explosion");
                                        if !b.summoned {
                                            b.summoned = true;
                                            self.spawn_enemy(EnemyKind::Drone, ax + 110.0, Some(100.0));
                                            self.spawn_enemy(EnemyKind::Drone, ax + 380.0, Some(100.0));
                                        }
                                        b.state = 0;
                                        b.timer = 0.75;
                                    }
                                }
                                _ => {
                                    b.state = 0;
                                    b.timer = 0.8;
                                }
                            }
                            let _ = ty;
                            b.x += b.vx * dt;
                            b.x = clampf(b.x, ax + 34.0 + b.w * 0.5, ax + VIEW_W - 34.0 - b.w * 0.5);
                        }
                    }
                    _ => {
                        if let Some((_pi, tx, _ty)) = target {
                            let dx = tx - b.x;
                            b.facing = if dx >= 0.0 { 1 } else { -1 };
                            let desired_y = 178.0 + (t * 2.0).sin() * 30.0;
                            b.y += (desired_y - b.y) * (dt * 4.0).min(1.0);
                            match b.state {
                                20 => {
                                    b.vx = 0.0;
                                    if b.state_t <= 0.0 {
                                        b.state = 0;
                                        b.timer = 0.4;
                                    }
                                }
                                0 => {
                                    b.vx = clampf(dx * 1.4, -100.0, 100.0);
                                    if b.timer <= 0.0 {
                                        b.vx = 0.0;
                                        let atk = b.attack_i % 3;
                                        b.attack_i += 1;
                                        match atk {
                                            0 => {
                                                b.state = 31;
                                                b.state_t = 0.25;
                                            }
                                            1 => {
                                                b.state = 32;
                                                b.state_t = 0.35;
                                            }
                                            _ => {
                                                b.state = 33;
                                                b.state_t = 0.0;
                                                b.burst = 22;
                                            }
                                        }
                                    }
                                }
                                31 => {
                                    if b.state_t <= 0.0 {
                                        for k in 0..14 {
                                            let ang = b.ring_angle + k as f32 * std::f32::consts::TAU / 14.0;
                                            self.spawn_ebullet(b.x, b.y - 34.0, ang.cos() * 205.0, ang.sin() * 205.0, 10.0, EBKind::Orb, 0xFF3D5A, 3.5);
                                        }
                                        b.ring_angle += 0.3;
                                        audio.sfx("spread");
                                        b.state = 0;
                                        b.timer = 0.5;
                                        self.boss_teleport(&mut b, true);
                                    }
                                }
                                32 => {
                                    if b.state_t <= 0.0 {
                                        for k in 0..7 {
                                            let off = (k as f32 - 3.0) * 38.0;
                                            let mx = clampf(tx + off, ax + 14.0, ax + VIEW_W - 14.0);
                                            self.beams.push(Beam { x: mx - 6.0, y: 0.0, w: 12.0, h: GY + 10.0, t: 0.0, telegraph: 0.65, active: 0.3, dmg: 18.0 });
                                        }
                                        audio.sfx("laser");
                                        b.state = 0;
                                        b.timer = 0.55;
                                    }
                                }
                                33 => {
                                    if b.state_t <= 0.0 {
                                        b.state_t = 0.08;
                                        for k in 0..2 {
                                            let ang = b.ring_angle + k as f32 * std::f32::consts::PI;
                                            self.spawn_ebullet(b.x, b.y - 34.0, ang.cos() * 210.0, ang.sin() * 210.0, 10.0, EBKind::Orb, 0xFFD23F, 3.5);
                                        }
                                        b.ring_angle += 0.4;
                                        b.burst -= 1;
                                        if b.burst <= 0 {
                                            b.state = 0;
                                            b.timer = 0.5;
                                            self.boss_teleport(&mut b, true);
                                        }
                                    }
                                }
                                _ => {
                                    b.state = 0;
                                    b.timer = 0.6;
                                }
                            }
                            b.x += b.vx * dt;
                            b.x = clampf(b.x, ax + 40.0 + b.w * 0.5, ax + VIEW_W - 40.0 - b.w * 0.5);
                        }
                    }
                }
            }
        }

        self.boss = Some(b);
    }
}

// ============================================================ BOSS PIXEL ART
pub fn draw_boss(b: &Boss, t: f32, cam_x: f32, target: Option<(f32, f32)>) {
    let x = (b.x - cam_x).round();
    let y = b.y.round();
    let facing = if b.facing >= 0 { 1.0 } else { -1.0 };
    let flash = b.flash > 0.0 || (b.invuln > 0.0 && ((t * 20.0) as i32) % 2 == 0);
    let alpha = if b.dead { (1.0 - b.dead_t / 2.2).max(0.0) } else { 1.0 };

    // AI sprite path: natural pixel size, centered on b.x, bottom edge at b.y.
    // The sprites face RIGHT, so flip_x when the boss faces left.
    if let Some(tex) = crate::art::boss_sprite(b.kind) {
        let w = tex.width();
        let h = tex.height();
        let mut col = if flash { WHITE } else { rgb(0xFFFFFF) };
        col.a = alpha;
        let dx = x - w * 0.5;
        let dy = y - h;
        draw_texture_ex(&tex, dx, dy, col, DrawTextureParams { dest_size: Some(vec2(w, h)), flip_x: b.facing < 0, ..Default::default() });
        if flash {
            // white flash overlay, same condition as the procedural body
            draw_rectangle(dx, dy, w, h, rgba(0xFFFFFF, alpha));
        }
        // muzzle flash when the boss fires (only the bosses whose procedural art draws one)
        if b.muzzle > 0.0 && matches!(b.kind, BossKind::Sniper | BossKind::Mech | BossKind::Kingpin) {
            let mx = x + facing * (w * 0.5 - 2.0);
            let my = y - h * 0.55;
            draw_rectangle(mx - 5.0, my - 6.0, 10.0, 12.0, rgb(0xFFF3A0));
            draw_rectangle(mx - 2.0, my - 3.0, 5.0, 6.0, rgb(0xFFD23F));
        }
        // special overlays preserved exactly as drawn by the procedural art
        match b.kind {
            BossKind::Mook => {
                if b.state == 5 {
                    for k in 0..3 {
                        let sx = x + ((t * 4.0 + k as f32 * 2.1).cos() * 14.0);
                        draw_rectangle(sx.round(), y - 70.0 + ((t * 6.0 + k as f32).sin() * 3.0).round(), 4.0, 4.0, rgb(0xFFD23F));
                    }
                }
            }
            BossKind::Sniper => {
                if b.state == 1 {
                    if let Some((tx, ty)) = target {
                        let sx = if b.facing >= 0 { b.x + 26.0 } else { b.x - 26.0 };
                        let sy = b.y - 24.0;
                        draw_line(sx - cam_x, sy, tx - cam_x, ty - 18.0, 1.0, rgba(0xFF3D3D, 0.55));
                        draw_circle(tx - cam_x, ty - 18.0, 2.5, rgb(0xFF3D3D));
                    }
                }
            }
            BossKind::Train => {
                let glow = 0.6 + 0.4 * (t * 12.0).sin();
                draw_circle(x + (if facing > 0.0 { 44.0 } else { -44.0 }), y - 30.0, 5.0, rgba(0xFFF3A0, glow));
                draw_circle(x + (if facing > 0.0 { 44.0 } else { -44.0 }), y - 16.0, 4.0, rgba(0xFF5A3D, glow));
                let cx = x + facing * 46.0;
                let tri1 = vec2(cx, y - 30.0); let tri2 = vec2(cx + facing * 70.0, y - 44.0); let tri3 = vec2(cx + facing * 70.0, y - 16.0);
                draw_triangle(tri1, tri2, tri3, rgba(0xFFF3A0, 0.16));
                if b.state == 1 && ((t * 8.0) as i32) % 2 == 0 {
                    draw_rectangle(x - 48.0, y - 54.0, 96.0, 4.0, rgb(0xFFD23F));
                }
            }
            BossKind::Mech => {
                if b.invuln > 0.0 {
                    draw_circle(x, y - 40.0, 52.0, rgba(0x2DE2E6, 0.14));
                    draw_circle(x, y - 40.0, 52.0, rgba(0x2DE2E6, 0.0));
                    for k in 0..8 {
                        let a = t * 2.0 + k as f32 * 0.785;
                        draw_rectangle(x + a.cos() * 50.0 - 2.0, y - 40.0 + a.sin() * 50.0 - 2.0, 4.0, 4.0, rgba(0x2DE2E6, 0.8));
                    }
                }
            }
            BossKind::Reaper => {
                if b.state == 10 || b.state == 14 {
                    for k in 0..3 {
                        let ph = (t * 8.0 + k as f32) % 1.0;
                        draw_rectangle(x - 46.0 - ph * 14.0, y - 44.0 - ph * 12.0, 6.0, 6.0, rgba(0xFF7A1A, 0.6 * (1.0 - ph)));
                    }
                }
            }
            BossKind::Frost => {
                for k in 0..4 {
                    let a = t * 1.5 + k as f32 * 1.57;
                    draw_rectangle(x + a.cos() * 26.0 - 2.0, y - 28.0 + a.sin() * 18.0 - 2.0, 4.0, 4.0, rgba(0xBFE4FF, 0.7));
                }
            }
            BossKind::Kingpin => {
                if b.phase == 2 && b.invuln > 0.0 {
                    for k in 0..8 { let a = t * 2.5 + k as f32 * 0.785; draw_rectangle(x + a.cos() * 56.0 - 2.0, y - 44.0 + a.sin() * 46.0 - 2.0, 4.0, 4.0, rgba(0xFFD23F, 0.85)); }
                } else if b.phase == 3 {
                    let bob = (t * 2.0).sin() * 4.0;
                    for k in 0..6 {
                        let a = t * 2.0 + k as f32 * 1.047;
                        draw_rectangle(x + a.cos() * 44.0 - 2.0, y - 44.0 + bob + a.sin() * 30.0 - 2.0, 4.0, 4.0, if k % 2 == 0 { rgb(0xFFD23F) } else { rgb(0xFF3D5A) });
                    }
                }
            }
            _ => {}
        }
        return;
    }
    let p = |lx: f32, ly: f32, w: f32, h: f32, col: u32| {
        let wx = if facing > 0.0 { x + lx } else { x - (lx + w) };
        let mut c = if flash { WHITE } else { rgb(col) };
        c.a = alpha;
        draw_rectangle(wx.round(), y + ly, w.max(1.0), h.max(1.0), c);
    };

    match b.kind {
        BossKind::Mook => {
            let lean = match b.state { 1 => -3.0, 2 => 4.0, 5 => 0.0, 6 => -2.0, _ => 0.0 };
            // legs
            p(-16.0, -22.0, 12.0, 18.0, 0x2B3550); p(4.0, -22.0, 12.0, 18.0, 0x2B3550);
            p(-18.0, -6.0, 15.0, 6.0, 0x111111); p(3.0, -6.0, 15.0, 6.0, 0x111111);
            // torso (tank top)
            p(-15.0 + lean, -48.0, 30.0, 27.0, 0xE9E9F2); p(-15.0 + lean, -48.0, 5.0, 27.0, 0xB9B9CC);
            p(-9.0 + lean, -46.0, 18.0, 5.0, 0xFFD23F);
            // chain
            p(-6.0 + lean, -42.0, 12.0, 2.0, 0xFFD23F); p(-2.0 + lean, -40.0, 4.0, 3.0, 0xFFD23F);
            // head
            p(-8.0 + lean, -62.0, 16.0, 14.0, 0x8D5524); p(-9.0 + lean, -64.0, 18.0, 5.0, 0xC62828);
            p(2.0 + lean, -61.0, 6.0, 3.0, 0xC62828); p(2.0 + lean, -57.0, 4.0, 3.0, 0x111111); p(-5.0 + lean, -57.0, 3.0, 3.0, 0x111111);
            // arms
            if b.state == 2 {
                p(10.0, -44.0, 18.0, 12.0, 0x8D5524); p(24.0, -46.0, 12.0, 14.0, 0xC62828);
                p(-16.0, -42.0, 10.0, 14.0, 0x6B3F1A);
            } else if b.state == 3 || b.state == 4 {
                p(-24.0 + lean, -64.0, 12.0, 22.0, 0x8D5524); p(12.0 + lean, -64.0, 12.0, 22.0, 0x8D5524);
                p(-26.0 + lean, -70.0, 16.0, 12.0, 0xC62828); p(10.0 + lean, -70.0, 16.0, 12.0, 0xC62828);
            } else {
                p(-26.0 + lean, -46.0, 12.0, 20.0, 0x8D5524); p(-28.0 + lean, -28.0, 15.0, 12.0, 0xC62828);
                p(14.0 + lean, -46.0, 12.0, 20.0, 0x8D5524); p(14.0 + lean, -28.0, 15.0, 12.0, 0xC62828);
            }
            if b.state == 5 {
                // stunned stars
                for k in 0..3 {
                    let sx = x + ((t * 4.0 + k as f32 * 2.1).cos() * 14.0);
                    draw_rectangle(sx.round(), y - 70.0 + ((t * 6.0 + k as f32).sin() * 3.0).round(), 4.0, 4.0, rgb(0xFFD23F));
                }
            }
        }
        BossKind::Sniper => {
            // crouched sniper with cloak
            p(-14.0, -12.0, 28.0, 12.0, 0x1E2A4A); p(-16.0, -4.0, 32.0, 4.0, 0x111122);
            p(-10.0, -30.0, 20.0, 18.0, 0x2A3A66); p(-10.0, -30.0, 5.0, 18.0, 0x1C284A);
            p(-6.0, -42.0, 13.0, 12.0, 0xC68642); p(-8.0, -45.0, 16.0, 5.0, 0x14142A);
            p(1.0, -38.0, 5.0, 3.0, 0xFF3D3D);
            // rifle
            p(-2.0, -26.0, 28.0, 4.0, 0x14141C); p(22.0, -28.0, 8.0, 3.0, 0x3A3A4A); p(6.0, -23.0, 4.0, 6.0, 0x14141C);
            if b.state == 1 {
                // aim laser sight
                if let Some((tx, ty)) = target {
                    let sx = if b.facing >= 0 { b.x + 26.0 } else { b.x - 26.0 };
                    let sy = b.y - 24.0;
                    draw_line(sx - cam_x, sy, tx - cam_x, ty - 18.0, 1.0, rgba(0xFF3D3D, 0.55));
                    draw_circle(tx - cam_x, ty - 18.0, 2.5, rgb(0xFF3D3D));
                }
            }
            if b.muzzle > 0.0 {
                p(28.0, -30.0, 8.0, 10.0, 0xFFF3A0); p(30.0, -28.0, 4.0, 6.0, 0xFFD23F);
            }
        }
        BossKind::Train => {
            // subway car
            p(-48.0, -46.0, 96.0, 40.0, 0xC8CCD8); p(-48.0, -46.0, 96.0, 5.0, 0xE8ECF4);
            p(-48.0, -28.0, 96.0, 6.0, 0xC62828);
            p(-48.0, -8.0, 96.0, 4.0, 0x2A2A3A);
            // windows
            for k in 0..4 {
                p(-40.0 + k as f32 * 20.0, -40.0, 14.0, 10.0, 0x1A2A4A);
                p(-40.0 + k as f32 * 20.0, -40.0, 14.0, 2.0, 0x6A8AB8);
            }
            // front lights (facing side)
            let fx = if facing > 0.0 { 34.0 } else { -48.0 };
            p(fx, -38.0, 14.0, 22.0, 0x1A1A2A);
            let glow = 0.6 + 0.4 * (t * 12.0).sin();
            draw_circle(x + (if facing > 0.0 { 44.0 } else { -44.0 }), y - 30.0, 5.0, rgba(0xFFF3A0, glow));
            draw_circle(x + (if facing > 0.0 { 44.0 } else { -44.0 }), y - 16.0, 4.0, rgba(0xFF5A3D, glow));
            // headlight cone
            let cx = x + facing * 46.0;
            let tri1 = vec2(cx, y - 30.0); let tri2 = vec2(cx + facing * 70.0, y - 44.0); let tri3 = vec2(cx + facing * 70.0, y - 16.0);
            draw_triangle(tri1, tri2, tri3, rgba(0xFFF3A0, 0.16));
            // cowcatcher
            p(if facing > 0.0 { 40.0 } else { -50.0 }, -8.0, 10.0, 6.0, 0x3A3A4A);
            // wheels
            for k in 0..3 {
                let wx = -36.0 + k as f32 * 30.0;
                draw_circle(x + wx, y - 4.0, 5.0, rgb(0x14141C));
                draw_circle(x + wx, y - 4.0, 2.0, rgb(0x555566));
            }
            // graffiti
            font::draw_raw("G LINE", x - 22.0, y - 24.0, rgb(0xFF3D8B), 1.0);
            if b.state == 1 {
                // warning flicker
                if ((t * 8.0) as i32) % 2 == 0 {
                    draw_rectangle(x - 48.0, y - 54.0, 96.0, 4.0, rgb(0xFFD23F));
                }
            }
        }
        BossKind::Mech => {
            // legs
            p(-26.0, -26.0, 16.0, 22.0, 0x3A4466); p(10.0, -26.0, 16.0, 22.0, 0x3A4466);
            p(-30.0, -8.0, 22.0, 8.0, 0x1E2440); p(8.0, -8.0, 22.0, 8.0, 0x1E2440);
            // torso
            p(-22.0, -66.0, 44.0, 40.0, 0x4A5A8A); p(-22.0, -66.0, 8.0, 40.0, 0x33406A);
            p(-14.0, -60.0, 28.0, 14.0, 0x1E2A4A); p(-10.0, -56.0, 8.0, 6.0, 0xFFD23F); p(2.0, -56.0, 8.0, 6.0, 0xFF3D3D);
            // cockpit head
            p(-9.0, -82.0, 18.0, 16.0, 0x2A3454); p(-6.0, -78.0, 12.0, 5.0, 0xFF3D3D);
            // cannon arm (facing side)
            p(if facing > 0.0 { 14.0 } else { -36.0 }, -60.0, 22.0, 12.0, 0x3A4466);
            p(if facing > 0.0 { 30.0 } else { -44.0 }, -58.0, 14.0, 6.0, 0x1A1E30);
            // other arm
            p(-34.0, -58.0, 14.0, 26.0, 0x3A4466); p(-36.0, -34.0, 18.0, 10.0, 0x2A3454);
            if b.muzzle > 0.0 {
                let mx = if facing > 0.0 { 46.0 } else { -50.0 };
                p(mx, -64.0, 10.0, 14.0, 0xFFF3A0);
            }
            // shield bubble
            if b.invuln > 0.0 {
                draw_circle(x, y - 40.0, 52.0, rgba(0x2DE2E6, 0.14));
                draw_circle(x, y - 40.0, 52.0, rgba(0x2DE2E6, 0.0));
                for k in 0..8 {
                    let a = t * 2.0 + k as f32 * 0.785;
                    draw_rectangle(x + a.cos() * 50.0 - 2.0, y - 40.0 + a.sin() * 50.0 - 2.0, 4.0, 4.0, rgba(0x2DE2E6, 0.8));
                }
            }
        }
        BossKind::Reaper => {
            // wheels
            draw_circle(x - 26.0, y - 12.0, 14.0, rgb(0x111118));
            draw_circle(x + 26.0, y - 12.0, 14.0, rgb(0x111118));
            draw_circle(x - 26.0, y - 12.0, 6.0, rgb(0x555566));
            draw_circle(x + 26.0, y - 12.0, 6.0, rgb(0x555566));
            // body
            p(-34.0, -32.0, 68.0, 20.0, 0xC62828); p(-34.0, -32.0, 68.0, 4.0, 0xE84545);
            p(-20.0, -40.0, 30.0, 10.0, 0x8A1A1A); p(8.0, -38.0, 14.0, 8.0, 0xFFD23F);
            // spikes
            for k in 0..4 { p(-26.0 + k as f32 * 16.0, -38.0, 5.0, 7.0, 0x8A8A9A); }
            // rider
            p(-8.0, -52.0, 16.0, 14.0, 0x2A2A33); p(-6.0, -64.0, 12.0, 12.0, 0xD9D9E2);
            p(-4.0, -60.0, 3.0, 4.0, 0x111111); p(2.0, -60.0, 3.0, 4.0, 0x111111); p(-2.0, -55.0, 5.0, 2.0, 0x111111);
            // exhaust pipes
            p(-42.0, -38.0, 8.0, 16.0, 0x555566); p(-44.0, -42.0, 12.0, 5.0, 0x8A8A9A);
            if b.state == 10 || b.state == 14 {
                for k in 0..3 {
                    let ph = (t * 8.0 + k as f32) % 1.0;
                    draw_rectangle(x - 46.0 - ph * 14.0, y - 44.0 - ph * 12.0, 6.0, 6.0, rgba(0xFF7A1A, 0.6 * (1.0 - ph)));
                }
            }
            // headlight
            draw_circle(x + facing * 34.0, y - 22.0, 4.0, rgb(0xFFF3A0));
        }
        BossKind::Frost => {
            // floating ice queen
            let bob = (t * 3.0).sin() * 2.0;
            // dress
            p(-14.0, -26.0 + bob, 28.0, 10.0, 0x9AD0FF); p(-18.0, -18.0 + bob, 36.0, 8.0, 0x7DB8F0); p(-22.0, -10.0 + bob, 44.0, 8.0, 0x5A9AE0);
            // torso
            p(-10.0, -42.0 + bob, 20.0, 18.0, 0xBFE4FF); p(-10.0, -42.0 + bob, 4.0, 18.0, 0x8AC4F0);
            p(-2.0, -38.0 + bob, 4.0, 4.0, 0x2DE2E6);
            // head + hair + crown
            p(-6.0, -54.0 + bob, 12.0, 12.0, 0xF0D0E0); p(-8.0, -58.0 + bob, 16.0, 6.0, 0xE8F4FF);
            p(-10.0, -50.0 + bob, 4.0, 14.0, 0xE8F4FF); p(6.0, -50.0 + bob, 4.0, 14.0, 0xE8F4FF);
            p(2.0, -51.0 + bob, 2.0, 2.0, 0x1A3A6A); p(-4.0, -51.0 + bob, 2.0, 2.0, 0x1A3A6A);
            // crown spikes
            for k in 0..5 { p(-7.0 + k as f32 * 3.5, -64.0 + bob - (k % 2) as f32 * 3.0, 2.0, 7.0, 0x9AD0FF); }
            // arms
            p(-16.0, -40.0 + bob, 8.0, 14.0, 0xBFE4FF); p(8.0, -40.0 + bob, 8.0, 14.0, 0xBFE4FF);
            draw_circle(x - 13.0, y - 26.0 + bob, 3.0, rgba(0x2DE2E6, 0.8));
            draw_circle(x + 13.0, y - 26.0 + bob, 3.0, rgba(0x2DE2E6, 0.8));
            // frost aura
            for k in 0..4 {
                let a = t * 1.5 + k as f32 * 1.57;
                draw_rectangle(x + a.cos() * 26.0 - 2.0, y - 28.0 + a.sin() * 18.0 - 2.0, 4.0, 4.0, rgba(0xBFE4FF, 0.7));
            }
        }
        BossKind::Crusher => {
            // treads
            p(-36.0, -24.0, 28.0, 24.0, 0x2A2A36); p(8.0, -24.0, 28.0, 24.0, 0x2A2A36);
            for k in 0..3 { p(-34.0 + k as f32 * 9.0, -12.0, 4.0, 4.0, 0x6A6A7A); p(10.0 + k as f32 * 9.0, -12.0, 4.0, 4.0, 0x6A6A7A); }
            // torso
            p(-30.0, -66.0, 60.0, 42.0, 0x8A6A2A); p(-30.0, -66.0, 60.0, 6.0, 0xC98A2A);
            // hazard stripes
            for k in 0..5 { p(-26.0 + k as f32 * 12.0, -50.0, 6.0, 8.0, 0xFFD23F); }
            p(-16.0, -62.0, 32.0, 8.0, 0x1A1A22);
            // head
            p(-10.0, -80.0, 20.0, 14.0, 0x5A5A6A); p(-6.0, -76.0, 12.0, 5.0, 0xFF3D3D);
            // stacks
            p(-24.0, -82.0, 6.0, 16.0, 0x3A3A4A); p(18.0, -82.0, 6.0, 16.0, 0x3A3A4A);
            // piston arms
            let slam = b.state == 10;
            if slam { p(-46.0, -60.0, 14.0, 46.0, 0x6A6A7A); p(32.0, -60.0, 14.0, 46.0, 0x6A6A7A); p(-48.0, -18.0, 18.0, 16.0, 0xC98A2A); p(30.0, -18.0, 18.0, 16.0, 0xC98A2A); }
            else { p(-46.0, -64.0, 14.0, 30.0, 0x6A6A7A); p(32.0, -64.0, 14.0, 30.0, 0x6A6A7A); p(-48.0, -38.0, 18.0, 14.0, 0xC98A2A); p(30.0, -38.0, 18.0, 14.0, 0xC98A2A); }
            // glowing eye pulse
            if ((t * 5.0) as i32) % 2 == 0 { p(-4.0, -76.0, 8.0, 5.0, 0xFFD23F); }
        }
        BossKind::Mutant => {
            let leap = b.state == 12;
            // legs
            p(-18.0, -22.0, 12.0, 18.0, 0x5A3A7A); p(6.0, -22.0, 12.0, 18.0, 0x5A3A7A);
            p(-20.0, -6.0, 15.0, 6.0, 0x2A1A3A); p(6.0, -6.0, 15.0, 6.0, 0x2A1A3A);
            // torso
            p(-22.0, -52.0, 44.0, 32.0, 0x4FA845); p(-22.0, -52.0, 8.0, 32.0, 0x3A8034);
            p(-10.0, -40.0, 20.0, 6.0, 0x2A5A22); p(-6.0, -48.0, 12.0, 4.0, 0x6BC95C);
            // head
            p(-13.0, -70.0, 26.0, 18.0, 0x6BC95C); p(-15.0, -74.0, 12.0, 5.0, 0x3A8034);
            p(2.0, -66.0, 7.0, 5.0, 0xFFE23F); p(-10.0, -66.0, 7.0, 5.0, 0xFFE23F);
            p(-4.0, -58.0, 16.0, 5.0, 0x2A1A3A); p(-1.0, -58.0, 3.0, 3.0, 0xFFFFFF); p(4.0, -58.0, 3.0, 3.0, 0xFFFFFF);
            // huge arms
            let ay = if leap { -8.0 } else { 0.0 };
            p(-38.0, -54.0 + ay, 16.0, 36.0, 0x3A8034); p(-42.0, -22.0 + ay, 20.0, 12.0, 0x6BC95C);
            p(22.0, -54.0 + ay, 16.0, 36.0, 0x3A8034); p(22.0, -22.0 + ay, 20.0, 12.0, 0x6BC95C);
            for k in 0..3 { p(-42.0 + k as f32 * 6.0, -12.0 + ay, 4.0, 8.0, 0xD9F2C8); p(24.0 + k as f32 * 6.0, -12.0 + ay, 4.0, 8.0, 0xD9F2C8); }
            // pulsing sore
            let pulse = 0.5 + 0.5 * (t * 6.0).sin();
            draw_circle(x, y - 36.0, 5.0, rgba(0xFF3D8B, 0.5 + 0.3 * pulse));
        }
        BossKind::Warden => {
            // floating zero-g sentinel
            let bob = (t * 2.0).sin() * 3.0;
            // outer ring
            for k in 0..12 {
                let a = t * 1.2 + k as f32 * 0.5236;
                draw_rectangle(x + a.cos() * 30.0 - 3.0, y - 32.0 + bob + a.sin() * 12.0 - 3.0, 6.0, 6.0, rgb(0xB967FF));
            }
            // core
            draw_circle(x, y - 32.0 + bob, 20.0, rgb(0x2A1A4A));
            draw_circle(x, y - 32.0 + bob, 16.0, rgb(0x4A2A8A));
            draw_circle(x, y - 32.0 + bob, 10.0, rgb(0x2DE2E6));
            // eye
            draw_circle(x, y - 32.0 + bob, 5.0, rgb(0x0A0A1A));
            draw_circle(x + (if facing > 0.0 { 2.0 } else { -2.0 }), y - 32.0 + bob, 2.0, rgb(0xFF3D5A));
            // halo
            p(-2.0, -62.0 + bob, 4.0, 10.0, 0x9AD0FF);
            // floating legs
            for k in 0..3 {
                let lx = -14.0 + k as f32 * 14.0;
                p(lx, -10.0 + bob + (t * 3.0 + k as f32).sin() * 2.0, 6.0, 12.0, 0x6A4AAA);
                p(lx + 1.0, 0.0 + bob, 4.0, 4.0, 0x2DE2E6);
            }
            if b.state == 11 {
                p(-3.0, -44.0 + bob, 6.0, 8.0, 0xFFFFFF);
            }
        }
        BossKind::Kingpin => {
            if b.phase == 1 {
                // golden crime boss
                p(-16.0, -26.0, 14.0, 22.0, 0x2A2440); p(2.0, -26.0, 14.0, 22.0, 0x2A2440);
                p(-18.0, -8.0, 16.0, 8.0, 0x111111); p(2.0, -8.0, 16.0, 8.0, 0x111111);
                p(-18.0, -58.0, 36.0, 34.0, 0xFFD23F); p(-18.0, -58.0, 7.0, 34.0, 0xC99A1A);
                p(-6.0, -56.0, 12.0, 30.0, 0xF4F1FF); p(-3.0, -54.0, 6.0, 6.0, 0xFF3D5A);
                p(-12.0, -74.0, 24.0, 16.0, 0xE8B48C); p(-13.0, -80.0, 26.0, 8.0, 0xFFD23F);
                for k in 0..4 { p(-11.0 + k as f32 * 6.5, -86.0, 4.0, 8.0, 0xFFD23F); }
                p(2.0, -70.0, 5.0, 4.0, 0x111111); p(-8.0, -70.0, 5.0, 4.0, 0x111111);
                p(-4.0, -63.0, 12.0, 3.0, 0x2A1A1A);
                // arms + shotgun
                p(-32.0, -54.0, 14.0, 26.0, 0xFFD23F); p(18.0, -54.0, 14.0, 26.0, 0xFFD23F);
                let gx = if facing > 0.0 { 22.0 } else { -42.0 };
                p(gx, -46.0, 20.0, 5.0, 0x1A1A22); p(gx + (if facing > 0.0 { 14.0 } else { -6.0 }), -48.0, 8.0, 4.0, 0x555566);
                if b.muzzle > 0.0 { p(gx + (if facing > 0.0 { 24.0 } else { -14.0 }), -52.0, 10.0, 12.0, 0xFFF3A0); }
            } else if b.phase == 2 {
                // mech armour (bigger)
                p(-24.0, -28.0, 18.0, 24.0, 0x3A2A4A); p(8.0, -28.0, 18.0, 24.0, 0x3A2A4A);
                p(-28.0, -8.0, 24.0, 8.0, 0x14141C); p(6.0, -8.0, 24.0, 8.0, 0x14141C);
                p(-26.0, -66.0, 52.0, 40.0, 0xC62828); p(-26.0, -66.0, 9.0, 40.0, 0x8A1A1A);
                p(-14.0, -60.0, 28.0, 16.0, 0xFFD23F); p(-8.0, -56.0, 16.0, 8.0, 0x1A1A22);
                p(-10.0, -82.0, 20.0, 16.0, 0x8A1020); p(-6.0, -78.0, 12.0, 5.0, 0xFFD23F);
                // crown on mech
                for k in 0..3 { p(-8.0 + k as f32 * 7.0, -88.0, 4.0, 7.0, 0xFFD23F); }
                // cannon arms
                p(-42.0, -62.0, 16.0, 30.0, 0x8A1020); p(26.0, -62.0, 16.0, 30.0, 0x8A1020);
                p(-44.0, -36.0, 20.0, 12.0, 0xFFD23F); p(24.0, -36.0, 20.0, 12.0, 0xFFD23F);
                let gx = if facing > 0.0 { 26.0 } else { -46.0 };
                p(gx, -56.0, 20.0, 8.0, 0x1A1A22);
                if b.muzzle > 0.0 { p(gx + (if facing > 0.0 { 18.0 } else { -10.0 }), -60.0, 10.0, 14.0, 0xFFF3A0); }
                if b.invuln > 0.0 {
                    for k in 0..8 { let a = t * 2.5 + k as f32 * 0.785; draw_rectangle(x + a.cos() * 56.0 - 2.0, y - 44.0 + a.sin() * 46.0 - 2.0, 4.0, 4.0, rgba(0xFFD23F, 0.85)); }
                }
            } else {
                // phase 3: floating asphalt fury
                let bob = (t * 2.0).sin() * 4.0;
                // cape
                p(-30.0, -56.0 + bob, 60.0, 40.0, 0x5A0A1A); p(-36.0, -30.0 + bob, 72.0, 22.0, 0x3A0812);
                // body
                p(-18.0, -60.0 + bob, 36.0, 36.0, 0x1A1A2A); p(-18.0, -60.0 + bob, 7.0, 36.0, 0x0E0E1A);
                p(-8.0, -56.0 + bob, 16.0, 26.0, 0xFF3D5A); p(-2.0, -50.0 + bob, 4.0, 4.0, 0xFFD23F);
                // head + burning crown
                p(-11.0, -76.0 + bob, 22.0, 16.0, 0x2A1A2A); p(2.0, -72.0 + bob, 6.0, 4.0, 0xFFD23F); p(-8.0, -72.0 + bob, 6.0, 4.0, 0xFFD23F);
                for k in 0..5 {
                    let fh = 8.0 + ((t * 10.0 + k as f32 * 1.7).sin() + 1.0) * 3.0;
                    p(-11.0 + k as f32 * 4.6, -80.0 + bob - fh, 4.0, fh, if k % 2 == 0 { 0xFFD23F } else { 0xFF7A1A });
                }
                // arms wreathed in fire
                p(-32.0, -56.0 + bob, 14.0, 30.0, 0xFF3D5A); p(18.0, -56.0 + bob, 14.0, 30.0, 0xFF3D5A);
                draw_circle(x - 25.0, y - 26.0 + bob, 8.0, rgba(0xFFD23F, 0.65));
                draw_circle(x + 25.0, y - 26.0 + bob, 8.0, rgba(0xFFD23F, 0.65));
                // orbiting embers
                for k in 0..6 {
                    let a = t * 2.0 + k as f32 * 1.047;
                    draw_rectangle(x + a.cos() * 44.0 - 2.0, y - 44.0 + bob + a.sin() * 30.0 - 2.0, 4.0, 4.0, if k % 2 == 0 { rgb(0xFFD23F) } else { rgb(0xFF3D5A) });
                }
            }
        }
    }
}
