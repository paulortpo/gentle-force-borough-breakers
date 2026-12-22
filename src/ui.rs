// World rendering, HUD, menus and all screen UIs (canvas-drawn with the bitmap font).
#![allow(dead_code)]

use macroquad::prelude::*;

use crate::audio::AudioEngine;
use crate::bg::theme;
use crate::bosses::draw_boss;
use crate::data::*;
use crate::font;
use crate::game::*;
use crate::gfx::*;
use crate::util::*;

/// Wrap a whole text word-by-word once (mirrors the font module's wrap rules).
fn wrap_full_lines(s: &str, max_w: f32, scale: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for para in s.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
            if font::text_width(&cand, scale) > max_w && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur = word.to_string();
            } else {
                cur = cand;
            }
        }
        lines.push(cur);
    }
    lines
}

/// Typewriter reveal: draws only the first `revealed` characters across the
/// pre-wrapped lines, keeping the same centered look as font::text_wrap_c.
fn draw_type_c(lines: &[String], cx: f32, y: f32, color: Color, scale: f32, line_h: f32, revealed: usize) -> f32 {
    let mut remaining = revealed;
    let mut cy = y;
    for line in lines {
        if remaining == 0 {
            break;
        }
        let take: String = line.chars().take(remaining).collect();
        let n = take.chars().count();
        font::text_c(&take, cx, cy, color, scale);
        remaining -= n;
        cy += line_h;
    }
    cy
}

/// Ease-out cubic in [0, 1].
fn ease_out(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u)
}

/// Filled 5-point star with a 1px outline (used by the level-clear rating).
fn draw_star(cx: f32, cy: f32, r: f32, fill: Color, line: Color) {
    let rot = -std::f32::consts::FRAC_PI_2;
    let ri = r * 0.45;
    let mut pts = [(0.0f32, 0.0f32); 10];
    for k in 0..5 {
        let ao = rot + k as f32 * std::f32::consts::TAU / 5.0;
        let ai = ao + std::f32::consts::TAU / 10.0;
        pts[k * 2] = (cx + ao.cos() * r, cy + ao.sin() * r);
        pts[k * 2 + 1] = (cx + ai.cos() * ri, cy + ai.sin() * ri);
    }
    for k in 0..10 {
        let (x1, y1) = pts[k];
        let (x2, y2) = pts[(k + 1) % 10];
        draw_triangle(Vec2::new(cx, cy), Vec2::new(x1, y1), Vec2::new(x2, y2), fill);
    }
    for k in 0..10 {
        let (x1, y1) = pts[k];
        let (x2, y2) = pts[(k + 1) % 10];
        draw_line(x1, y1, x2, y2, 1.0, line);
    }
}

/// Draw a background texture cropped to the target aspect (top-center crop),
/// optionally tinted dark for locked levels.
fn draw_bg_thumb(tex: &Texture2D, x: f32, y: f32, w: f32, h: f32, dark: bool) {
    let tw = tex.width();
    let th = tex.height().max(1.0);
    let a = w / h;
    let (sx, sy, sw, sh) = if tw / th >= a {
        let cw = th * a;
        ((tw - cw) * 0.5, 0.0, cw, th)
    } else {
        (0.0, 0.0, tw, tw / a)
    };
    let tint = if dark { Color::new(0.25, 0.25, 0.32, 1.0) } else { WHITE };
    draw_texture_ex(tex, x, y, tint, DrawTextureParams { source: Some(Rect::new(sx, sy, sw, sh)), dest_size: Some(vec2(w, h)), ..Default::default() });
}

impl Game {
    // ============================================================ FRAME DRAW
    pub fn draw(&mut self) {
        self.ui_buttons.clear();
        match self.screen {
            Screen::Title => {
                self.draw_title_scene();
                self.draw_title_ui();
            }
            Screen::Levels => {
                self.draw_menu_bg();
                self.draw_levels_ui();
            }
            Screen::Select => {
                self.draw_menu_bg();
                self.draw_select_ui();
            }
            Screen::Story => {
                self.draw_menu_bg();
                self.draw_story_ui();
            }
            Screen::Help => {
                self.draw_menu_bg();
                self.draw_help_ui();
            }
            Screen::Ranking => {
                self.draw_menu_bg();
                self.draw_ranking_ui();
            }
            Screen::Achievements => {
                self.draw_menu_bg();
                self.draw_achievements_ui();
            }
            Screen::Credits => {
                self.draw_menu_bg();
                self.draw_credits_ui();
            }
            Screen::Playing => {
                self.draw_world();
                self.draw_hud();
                self.draw_toasts();
                self.draw_touch_controls();
            }
            Screen::Paused => {
                self.draw_world();
                self.draw_hud();
                self.draw_pause_ui();
            }
            Screen::LevelClear => {
                self.draw_world();
                self.draw_hud();
                self.draw_levelclear_ui();
            }
            Screen::GameOver => {
                self.draw_world();
                self.draw_hud();
                self.draw_gameover_ui();
            }
            Screen::Victory => {
                self.draw_world();
                self.draw_hud();
                self.draw_victory_ui();
            }
        }
        if self.debug_on {
            let mut lines: Vec<String> = Vec::new();
            lines.push(format!("SCREEN {:?} T {:.1} FPS {}", self.screen, self.time, 1.0 / get_frame_time().max(0.0001)));
            lines.push(format!("CAM {:.0} LVL {} W {:.0} BOSS {} ACTIVE {} INTRO {:.1}", self.cam_x, self.level_index + 1, self.level.width, if self.boss.is_some() { "Y" } else { "N" }, self.boss_active, self.boss_intro));
            for p in &self.players {
                lines.push(format!("P{} X {:.0} Y {:.0} HP {:.0} LIVES {} DEAD {} OUT {} INV {:.1} WPN {:?} AMMO {}", p.id + 1, p.x, p.y, p.hp, p.lives, p.dead, p.out, p.invuln, p.weapon, p.ammo));
            }
            if let Some(b) = &self.boss {
                lines.push(format!("BOSS {:?} X {:.0} Y {:.0} HP {:.0}/{:.0} PH {} ST {} ST_T {:.2} DEAD {} T {:.2}", b.kind, b.x, b.y, b.hp, b.max_hp, b.phase, b.state, b.state_t, b.dead, b.dead_t));
            }
            lines.push(format!("ENEMIES {} EBULLETS {} BEAMS {} MARKERS {}", self.enemies.len(), self.ebullets.len(), self.beams.len(), self.markers.len()));
            let mut y = 40.0;
            draw_rectangle(2.0, y - 2.0, 300.0, 8.0 * lines.len() as f32 + 4.0, rgba(0x000000, 0.7));
            for l in &lines {
                font::text(l, 5.0, y, rgb(0x7DFF6B), 1.0);
                y += 8.0;
            }
        }
    }

    // ============================================================ SHARED UI PIECES
    fn dim(&self, a: f32) {
        draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, rgba(0x05050E, a));
    }

    fn panel(&self, x: f32, y: f32, w: f32, h: f32) {
        draw_rectangle(x + 3.0, y + 3.0, w, h, rgb(0x05050C));
        draw_rectangle(x, y, w, h, rgba(0x12122A, 0.96));
        draw_rectangle_lines(x, y, w, h, 2.0, rgb(0x3C3C7A));
        draw_rectangle_lines(x + 3.0, y + 3.0, w - 6.0, h - 6.0, 1.0, rgb(0x2A2A55));
    }

    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, action: Action, primary: bool, disabled: bool) {
        let idx = self.ui_buttons.len();
        let focused = self.focus == idx && !disabled;
        let (bg, fg, border) = if disabled {
            (rgb(0x14142A), rgb(0x4A4A70), rgb(0x2A2A50))
        } else if focused {
            (if primary { rgb(0xFFD23F) } else { rgb(0x2DE2E6) }, rgb(0x06121A), rgb(0xFFFFFF))
        } else if primary {
            (rgb(0xFF3D8B), rgb(0xFFFFFF), rgb(0xFFD0E2))
        } else {
            (rgb(0x1D1D3D), rgb(0xF4F1FF), rgb(0x3C3C7A))
        };
        draw_rectangle(x + 2.0, y + 2.0, w, h, rgb(0x05050C));
        draw_rectangle(x, y, w, h, bg);
        draw_rectangle_lines(x, y, w, h, 1.5, border);
        font::text_c(label, x + w * 0.5, y + ((h - 7.0) * 0.5).round(), fg, 1.0);
        if !disabled {
            self.ui_buttons.push((Rect::new(x, y, w, h), action));
        }
    }

    fn draw_menu_bg(&self) {
        if let Some(tex) = crate::art::title() {
            draw_texture_ex(&tex, 0.0, 0.0, WHITE, DrawTextureParams { source: Some(Rect::new(16.0, 9.0, VIEW_W, VIEW_H)), dest_size: Some(vec2(VIEW_W, VIEW_H)), ..Default::default() });
            self.dim(0.80);
            return;
        }
        let cam = (self.time * 10.0) % 1400.0;
        self.title_bg.draw(cam, self.time);
        draw_ground(&self.levels[0], cam, self.time);
        self.dim(0.72);
    }

    // ============================================================ TITLE
    fn draw_title_scene(&self) {
        if let Some(tex) = crate::art::title() {
            let pan = (((self.time * 3.0).sin() * 8.0) + 8.0).round();
            draw_texture_ex(&tex, 0.0, 0.0, WHITE, DrawTextureParams { source: Some(Rect::new(pan, 9.0, VIEW_W, VIEW_H)), dest_size: Some(vec2(VIEW_W, VIEW_H)), ..Default::default() });
            draw_rectangle(0.0, 0.0, VIEW_W, 118.0, rgba(0x0A0618, 0.40));
            draw_rectangle(0.0, 234.0, VIEW_W, 36.0, rgba(0x05050E, 0.74));
            return;
        }
        let cam = (self.time * 14.0) % 1400.0;
        self.title_bg.draw(cam, self.time);
        draw_ground(&self.levels[0], cam, self.time);
        let mut o = FighterOpts::default();
        o.scale = 1.5;
        o.t = self.time;
        draw_fighter(182.0, GY, CharId::Google, &o);
        draw_fighter(230.0, GY, CharId::Apple, &o);
        let mut o2 = o;
        o2.t = self.time + 0.7;
        draw_fighter(278.0, GY, CharId::Nvidia, &o2);
        if self.save.konami {
            let mut o3 = o;
            o3.t = self.time + 1.3;
            o3.facing = -1;
            draw_fighter(322.0, GY, CharId::Gentleman, &o3);
        }
    }

    fn draw_title_ui(&mut self) {
        let has_art = crate::art::title().is_some();
        // logo
        let (gy, fy, by) = if has_art { (6.0, 42.0, 86.0) } else { (8.0, 50.0, 103.0) };
        font::text_oc("GENTLE", 240.0, gy, rgb(0xFFD23F), rgb(0x1A0B2E), 5.0);
        font::text_oc("GENTLE", 238.0, gy, rgb(0xFFD23F), rgb(0xFF3D8B), 5.0);
        font::text_oc("FORCE", 240.0, fy, rgb(0x2DE2E6), rgb(0x0C1030), 6.0);
        font::text_oc("FORCE", 238.0, fy, rgb(0x2DE2E6), rgb(0xFF3D8B), 6.0);
        draw_rectangle(135.0, by, 210.0, 18.0, rgb(0xFF3D8B));
        draw_rectangle(137.0, by + 2.0, 206.0, 1.0, rgba(0xFFFFFF, 0.35));
        draw_rectangle(137.0, by + 15.0, 206.0, 1.0, rgba(0x000000, 0.35));
        font::text_c("BOROUGH BREAKERS", 240.0, by + 3.0, rgb(0xFFFFFF), 2.0);
        if has_art {
            font::text_oc("NUEVA YORK · 10 NIVELES · 3 VIDAS", 240.0, 108.0, rgb(0x2DE2E6), rgb(0x0A0618), 1.0);
            draw_rectangle(2.0, 128.0, 134.0, 86.0, rgba(0x05050E, 0.64));
            draw_rectangle(344.0, 128.0, 134.0, 86.0, rgba(0x05050E, 0.64));
            draw_rectangle_lines(2.0, 128.0, 134.0, 86.0, 1.0, rgba(0x3C3C7A, 0.9));
            draw_rectangle_lines(344.0, 128.0, 134.0, 86.0, 1.0, rgba(0x3C3C7A, 0.9));
        } else {
            font::text_c("NUEVA YORK · 10 NIVELES · 3 VIDAS", 240.0, 126.0, rgb(0x2DE2E6), 1.0);
        }
        let (lx, rx, bw) = if has_art { (6.0, 348.0, 126.0) } else { (8.0, 332.0, 140.0) };
        let y0 = if has_art { 132.0 } else { 146.0 };
        let step = if has_art { 19.0 } else { 19.0 };
        self.button(lx, y0, bw, 17.0, "JUGAR", Action::Play, true, false);
        self.button(lx, y0 + step, bw, 17.0, "NIVELES", Action::GoLevels, false, false);
        self.button(lx, y0 + step * 2.0, bw, 17.0, "HISTORIA", Action::GoStory, false, false);
        self.button(lx, y0 + step * 3.0, bw, 17.0, "COMO JUGAR", Action::GoHelp, false, false);
        self.button(rx, y0, bw, 17.0, "RANKING", Action::GoRanking, false, false);
        self.button(rx, y0 + step, bw, 17.0, "LOGROS", Action::GoAchievements, false, false);
        self.button(rx, y0 + step * 2.0, bw, 17.0, "CREDITOS", Action::GoCredits, false, false);
        let mute_label = if self.save.muted { "SONIDO: OFF" } else { "SONIDO: ON" };
        self.button(rx, y0 + step * 3.0, bw, 17.0, mute_label, Action::ToggleMute, false, false);

        font::text_oc("INSPIRADO EN FIGHTING FORCE (PS1, 1997) · GENTLEMAN GAME JAM", 240.0, 240.0, rgba(0xF4F1FF, 0.92), rgb(0x05050E), 1.0);
        if self.save.konami {
            font::text_oc("MODO GENTLEMAN ACTIVO · PERSONAJE SECRETO DESBLOQUEADO", 240.0, 252.0, rgb(0xFFD23F), rgb(0x05050E), 1.0);
        } else {
            font::text_oc("CODIGO KONAMI: ARRIBA ARRIBA ABAJO ABAJO IZQ DER IZQ DER B A", 240.0, 252.0, rgba(0xA7A3C9, 1.0), rgb(0x05050E), 1.0);
        }
        if self.flash_screen > 0.0 {
            draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, rgba(0xFFFFFF, self.flash_screen));
        }
    }

    // ============================================================ STORY (slideshow con imágenes)
    fn draw_initials_compact(&mut self, y: f32) {
        for i in 0..3 {
            let x = 240.0 - 70.0 + i as f32 * 48.0;
            let selected = self.initial_slot == i;
            self.button(x, y, 12.0, 18.0, "+", Action::InitUp(i), false, false);
            draw_rectangle(x + 13.0, y, 20.0, 18.0, if selected { rgb(0x0A0A18) } else { rgb(0x15152C) });
            draw_rectangle_lines(x + 13.0, y, 20.0, 18.0, 1.5, if selected { rgb(0xFFD23F) } else { rgb(0x3C3C7A) });
            let ch = CHARSET[self.save.initials[i].min(CHARSET.len() - 1)] as char;
            font::text_c(&ch.to_string(), x + 23.0, y + 2.0, rgb(if selected { 0xFFD23F } else { 0x2DE2E6 }), 2.0);
            self.ui_buttons.push((Rect::new(x + 13.0, y, 20.0, 18.0), Action::SetSlot(i)));
            self.button(x + 34.0, y, 12.0, 18.0, "-", Action::InitDown(i), false, false);
        }
    }

    fn draw_story_ui(&mut self) {
        self.panel(22.0, 6.0, 436.0, 258.0);
        let total = STORY_SLIDES.len();
        let idx = self.story_slide.min(total - 1);
        let (title, body) = STORY_SLIDES[idx];
        let last = idx == total - 1;
        let st = self.story_t;
        // illustration: slide-in from the right (ease-out 0.45s) + slow Ken Burns zoom
        let ix = 136.0;
        let iy = 13.0;
        let iw = 208.0;
        let ih = 117.0;
        let p = (st / 0.45).min(1.0);
        let ease = 1.0 - (1.0 - p).powi(3);
        let zoom = 1.0 + 0.05 * (st.min(6.0) / 6.0);
        draw_rectangle(ix - 3.0, iy - 3.0, iw + 6.0, ih + 6.0, rgb(0x05050C));
        if let Some(tex) = crate::art::story(idx + 1) {
            let tw = tex.width();
            let thh = tex.height();
            let sw = (tw / zoom).min(tw);
            let sh = (thh / zoom).min(thh);
            let sx = (tw - sw) * 0.5;
            let sy = (thh - sh) * 0.5;
            let dx = ix + (1.0 - ease) * 56.0;
            draw_texture_ex(&tex, dx, iy, WHITE, DrawTextureParams {
                source: Some(Rect::new(sx, sy, sw, sh)),
                dest_size: Some(vec2(iw, ih)),
                ..Default::default()
            });
        }
        draw_rectangle_lines(ix - 3.0, iy - 3.0, iw + 6.0, ih + 6.0, 2.0, rgb(0x3C3C7A));
        // progress dots: current pulses in size, completed ones are pink
        for k in 0..total {
            let dx = 240.0 - (total as f32 - 1.0) * 7.0 + k as f32 * 14.0;
            let col = if k == idx { 0xFFD23F } else if k < idx { 0xFF3D8B } else { 0x3C3C7A };
            let s = if k == idx { 6.0 + (st * 6.0).sin() * 1.5 } else { 6.0 };
            draw_rectangle(dx - s * 0.5, 139.0 - s * 0.5, s, s, rgb(col));
        }
        // title: slide up 6px on entry + subtle color pulse
        let tp = (st / 0.4).min(1.0);
        let te = 1.0 - (1.0 - tp).powi(3);
        let ty = 153.0 - 6.0 * te;
        let pulse = 0.5 + 0.5 * (st * 5.0).sin();
        font::text_oc(title, 240.0, ty, rgb(mix_hex(0xFFD23F, 0xFFF3A0, pulse)), rgb(0x1A0B2E), 2.0);
        // body: typewriter reveal over the once-wrapped lines
        let body_y = if last { 164.0 } else { 168.0 };
        let lines = wrap_full_lines(body, 384.0, 1.0);
        let total_chars: usize = body.chars().count();
        let revealed = ((st * 75.0) as usize).min(total_chars);
        let full = revealed >= total_chars;
        let _ = draw_type_c(&lines, 240.0, body_y, rgb(0xE8E4FF), 1.0, 9.0, revealed);
        if last {
            // callsign picker + personal line
            let name = self.save.initials_string();
            font::text_c(&format!("LA CALLE CUENTA CON VOS, {}.", name), 240.0, 196.0, rgb(0x2DE2E6), 1.0);
            self.draw_initials_compact(204.0);
        }
        // actions
        let base_label = if last {
            if self.story_start { "A LA CALLE!" } else { "ELEGIR PERSONAJE" }
        } else {
            "SIGUIENTE"
        };
        let blink = ((st * 3.0) as i32) % 2 == 0;
        let primary_label = if full && blink {
            format!("{}  >>", base_label)
        } else {
            base_label.to_string()
        };
        let primary_action = if last {
            if self.story_start { Action::BeginRun } else { Action::GoSelect }
        } else {
            Action::StoryNext
        };
        self.button(96.0, 232.0, 210.0, 18.0, &primary_label, primary_action, true, false);
        let skip_label = if self.story_start { "SALTAR" } else { "VOLVER" };
        let skip_action = if self.story_start { Action::StorySkip } else { Action::Back };
        self.button(318.0, 232.0, 76.0, 18.0, skip_label, skip_action, false, false);
    }

    // ============================================================ LEVEL SELECT
    fn draw_levels_ui(&mut self) {
        self.panel(16.0, 6.0, 448.0, 258.0);
        font::text_oc("SELECCION DE NIVEL", 240.0, 11.0, rgb(0xFFD23F), rgb(0x1A0B2E), 2.0);
        // page arrows + page dots
        self.button(22.0, 28.0, 20.0, 18.0, "<", Action::LevelPagePrev, false, false);
        self.button(438.0, 28.0, 20.0, 18.0, ">", Action::LevelPageNext, false, false);
        let page = self.level_page.min(1);
        for k in 0..2 {
            let dx = 233.0 + k as f32 * 14.0;
            draw_rectangle(dx, 36.0, 6.0, 6.0, rgb(if k == page { 0xFFD23F } else { 0x3C3C7A }));
        }
        // 5 level cards per page
        let base = page * 5;
        for row in 0..5 {
            let i = base + row;
            let x = 44.0;
            let y = 42.0 + row as f32 * 35.0;
            let w = 392.0;
            let h = 33.0;
            let lv = &self.levels[i];
            let unlocked = i <= self.save.unlocked;
            let idx = self.ui_buttons.len();
            let focused = unlocked && self.focus == idx;
            let bg = if !unlocked {
                rgb(0x14142A)
            } else if focused {
                rgb(0x2DE2E6)
            } else {
                rgb(0x1D1D3D)
            };
            let fg = if !unlocked {
                rgb(0x4A4A70)
            } else if focused {
                rgb(0x06121A)
            } else {
                rgb(0xF4F1FF)
            };
            draw_rectangle(x + 2.0, y + 2.0, w, h, rgb(0x05050C));
            draw_rectangle(x, y, w, h, bg);
            draw_rectangle_lines(x, y, w, h, 1.5, if focused { rgb(0xFFFFFF) } else { rgb(0x3C3C7A) });
            // background preview thumbnail (tinted dark when locked)
            if let Some(tex) = crate::art::bg(lv.theme) {
                draw_bg_thumb(&tex, x + 2.0, y + 2.0, 62.0, 29.0, !unlocked);
            }
            font::text(&format!("{:02} {}", i + 1, lv.name), x + 70.0, y + 4.0, fg, 1.0);
            if unlocked {
                font::text(lv.subtitle, x + 70.0, y + 15.0, if focused { rgb(0x06121A) } else { rgb(0xA7A3C9) }, 1.0);
                let tag = if self.save.tags[i] { "MARCA OK" } else { "MARCA --" };
                let tag_col = if focused { 0x06121A } else if self.save.tags[i] { 0xFFD23F } else { 0x6A6A9A };
                font::text_r(tag, x + w - 8.0, y + 4.0, rgb(tag_col), 1.0);
                self.ui_buttons.push((Rect::new(x, y, w, h), Action::StartLevel(i)));
            } else {
                font::text("BLOQUEADO - COMPLETA EL NIVEL ANTERIOR", x + 70.0, y + 15.0, rgb(0x6A6A9A), 1.0);
                font::text_r("MARCA --", x + w - 8.0, y + 4.0, rgb(0x4A4A70), 1.0);
            }
        }
        // secret level card (page 2 only): unlocked by all 10 GENTLE tags or the Konami code
        if page == 1 {
            let secret_ok = self.save.konami || self.save.tags.iter().all(|t| *t);
            if secret_ok {
                self.button(44.0, 221.0, 392.0, 17.0, "★ NIVEL SECRETO: GENTLE HQ · LA ROSA NEON ★", Action::StartLevel(10), true, false);
                if let Some(tex) = crate::art::bg(self.levels[10].theme) {
                    draw_bg_thumb(&tex, 48.0, 222.5, 14.0, 14.0, false);
                }
            } else {
                draw_rectangle(46.0, 223.0, 392.0, 17.0, rgb(0x14142A));
                draw_rectangle_lines(44.0, 221.0, 392.0, 17.0, 1.5, rgb(0x3C3C7A));
                font::text_c("NIVEL SECRETO: HALLA LOS 10 GRAFITIS GENTLE (O USA KONAMI)", 240.0, 226.0, rgb(0x6A6A9A), 1.0);
            }
        }
        self.button(180.0, 242.0, 120.0, 16.0, "VOLVER", Action::Back, false, false);
    }

    // ============================================================ CHARACTER SELECT
    fn draw_select_ui(&mut self) {
        self.panel(6.0, 4.0, 468.0, 262.0);
        font::text_oc("ELIGE TU LUCHADOR", 240.0, 10.0, rgb(0xFFD23F), rgb(0x1A0B2E), 2.0);
        self.button(18.0, 28.0, 104.0, 16.0, "1 JUGADOR", Action::SetMode(false), !self.coop, false);
        self.button(126.0, 28.0, 136.0, 16.0, "2 JUGADORES COOP", Action::SetMode(true), self.coop, false);
        if self.coop {
            let p1n = self.pick_p1.map(|i| CHAR_DEFS[i].name).unwrap_or("---");
            let p2n = self.pick_p2.map(|i| CHAR_DEFS[i].name).unwrap_or("---");
            self.button(268.0, 28.0, 98.0, 16.0, &format!("P1: {}", p1n), Action::SetTurn(0), self.select_turn == 0, false);
            self.button(370.0, 28.0, 98.0, 16.0, &format!("P2: {}", p2n), Action::SetTurn(1), self.select_turn == 1, false);
        } else {
            font::text_c("MODO SOLITARIO", 392.0, 33.0, rgba(0xA7A3C9, 0.9), 1.0);
        }

        for i in 0..4 {
            let cd = &CHAR_DEFS[i];
            let x = 18.0 + i as f32 * 112.0;
            let y = 50.0;
            let w = 108.0;
            let h = 178.0;
            let locked = cd.secret && !self.save.konami;
            let p1_sel = self.pick_p1 == Some(i);
            let p2_sel = self.pick_p2 == Some(i) && self.coop;
            let idx = self.ui_buttons.len();
            let focused = !locked && self.focus == idx;

            let base_bg = if p1_sel { 0x2A2440 } else if p2_sel { 0x1A2A40 } else { 0x1D1D3D };
            let card_bg = if locked { 0x1D1D3D } else { mix_hex(base_bg, cd.color, 0.14) };
            draw_rectangle(x + 2.0, y + 2.0, w, h, rgb(0x05050C));
            draw_rectangle(x, y, w, h, rgb(card_bg));
            if !locked {
                draw_rectangle(x, y, w, 3.0, rgb(cd.color));
            }
            let border = if locked {
                rgb(0x4A4A70)
            } else if focused {
                rgb(0xFFFFFF)
            } else if p1_sel {
                rgb(0xFFD23F)
            } else if p2_sel {
                rgb(0x2DE2E6)
            } else if cd.secret {
                rgb(0xFFD23F)
            } else {
                rgb(0x3C3C7A)
            };
            draw_rectangle_lines(x, y, w, h, 2.0, border);

            // preview window
            draw_rectangle(x + 4.0, y + 6.0, w - 8.0, 60.0, rgb(0x15152C));
            draw_rectangle(x + 4.0, y + 56.0, w - 8.0, 10.0, rgb(if locked { 0x23234A } else { mix_hex(0x23234A, cd.color, 0.35) }));
            draw_rectangle(x + 4.0, y + 6.0, w - 8.0, 2.0, rgba(0xFFFFFF, 0.12));

            if locked {
                font::text_c("???", x + w * 0.5, y + 24.0, rgb(0x6A6A9A), 2.0);
                font::text_c("BLOQUEADO", x + w * 0.5, y + 74.0, rgb(0x8A86B0), 1.0);
                font::text_wrap_c("ACTIVA EL CODIGO KONAMI EN EL TITULO PARA DESBLOQUEARLO.", x + w * 0.5, y + 92.0, 92.0, rgb(0xA7A3C9), 1.0, 9.0);
            } else {
                if let Some(tex) = crate::art::portrait(i) {
                    draw_texture_ex(&tex, x + 4.0, y + 6.0, WHITE, DrawTextureParams { source: Some(Rect::new(16.0, 0.0, 480.0, 288.0)), dest_size: Some(vec2(w - 8.0, 60.0)), ..Default::default() });
                    draw_rectangle(x + w - 46.0, y + 8.0, 40.0, 9.0, rgb(cd.color));
                    font::text_c(cd.company, x + w - 26.0, y + 9.0, rgb(if cd.color == 0xE8E8F0 { 0x1D1D1F } else { 0x06121A }), 1.0);
                } else {
                    let mut o = FighterOpts::default();
                    o.scale = 1.5;
                    o.t = self.time + i as f32 * 0.6;
                    o.facing = 1;
                    draw_fighter(x + w * 0.5, y + 66.0, cd.id, &o);
                }
                font::text_c(cd.name, x + w * 0.5, y + 70.0, rgb(0xFFFFFF), 1.0);
                font::text_c(cd.role, x + w * 0.5, y + 80.0, rgb(lighten_hex(cd.color, 0.25)), 1.0);
                let stats = [
                    ("VEL", (cd.speed - 120.0) / 80.0),
                    ("RES", (cd.hp - 70.0) / 80.0),
                    ("POT", (cd.dmg - 0.75) / 0.65),
                    ("CAD", (cd.fire_rate - 0.8) / 0.4),
                ];
                for (r, (lab, val)) in stats.iter().enumerate() {
                    let sy = y + 91.0 + r as f32 * 8.0;
                    font::text(lab, x + 5.0, sy, rgb(0xA7A3C9), 1.0);
                    draw_rectangle(x + 27.0, sy, 74.0, 5.0, rgb(0x0A0A18));
                    let v = clampf(*val, 0.1, 1.0);
                    draw_rectangle(x + 28.0, sy + 1.0, (72.0 * v).round(), 3.0, rgb(cd.color));
                }
                let ay = font::text_wrap_c(&format!("* {}", cd.ability_name), x + w * 0.5, y + 127.0, 96.0, rgb(0xFF3D8B), 1.0, 8.0);
                font::text_wrap_c(cd.ability_desc, x + w * 0.5, ay + 1.0, 96.0, rgb(0xD9D4FF), 1.0, 8.0);
                self.ui_buttons.push((Rect::new(x, y, w, h), Action::PickChar(i)));
                if p1_sel {
                    draw_rectangle(x + 4.0, y + 4.0, 18.0, 10.0, rgb(0xFFD23F));
                    font::text("P1", x + 6.0, y + 6.0, rgb(0x06121A), 1.0);
                }
                if p2_sel {
                    draw_rectangle(x + w - 22.0, y + 4.0, 18.0, 10.0, rgb(0x2DE2E6));
                    font::text("P2", x + w - 20.0, y + 6.0, rgb(0x06121A), 1.0);
                }
            }
        }

        self.button(16.0, 234.0, 96.0, 18.0, "VOLVER", Action::Back, false, false);
        let ready = self.pick_p1.is_some() && (!self.coop || self.pick_p2.is_some());
        self.button(352.0, 234.0, 112.0, 18.0, "A LA CALLE!", Action::StartRun, true, !ready);
        let hint = if self.coop {
            if self.select_turn == 0 {
                "JUGADOR 1: ELEGI TU PERSONAJE"
            } else {
                "JUGADOR 2: ELEGI TU PERSONAJE"
            }
        } else if ready {
            "LISTO: PULSA A LA CALLE!"
        } else {
            "ELEGI TU PERSONAJE"
        };
        font::text_c(hint, 232.0, 252.0, rgb(0x2DE2E6), 1.0);
    }

    // ============================================================ HELP (guia ilustrada de 5 paginas)
    fn draw_help_ui(&mut self) {
        self.panel(22.0, 6.0, 436.0, 258.0);
        font::text_oc("COMO JUGAR", 240.0, 12.0, rgb(0xFFD23F), rgb(0x1A0B2E), 2.0);
        let page = self.help_page.min(4);
        let page_titles = ["CONTROLES", "ARSENAL MW2 (15 ARMAS)", "POTENCIADORES", "PERSONAJES", "CONSEJOS"];
        font::text(page_titles[page], 34.0, 29.0, rgb(0xFFD23F), 1.0);
        font::text_r(&format!("PAGINA {}/5", page + 1), 450.0, 29.0, rgb(0xA7A3C9), 1.0);
        for k in 0..5 {
            let dx = 212.0 + k as f32 * 14.0;
            draw_rectangle(dx, 30.0, 6.0, 6.0, rgb(if k == page { 0xFFD23F } else { 0x3C3C7A }));
        }
        let framed = |tex: &Texture2D, x: f32, y: f32, w: f32, h: f32| {
            draw_rectangle(x - 3.0, y - 3.0, w + 6.0, h + 6.0, rgb(0x05050C));
            draw_texture_ex(tex, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
            draw_rectangle_lines(x - 3.0, y - 3.0, w + 6.0, h + 6.0, 2.0, rgb(0x3C3C7A));
        };
        let cyan = rgb(0x2DE2E6);
        let white = rgb(0xF4F1FF);
        let muted = rgb(0xA7A3C9);
        match page {
            0 => {
                if let Some(tex) = crate::art::help_art(0) {
                    framed(&tex, 34.0, 40.0, 176.0, 99.0);
                }
                let rows = [
                    ("MOVER", "A/D O FLECHAS"),
                    ("APUNTAR", "W/S O ARRIBA/ABAJO"),
                    ("DISPARAR", "J"),
                    ("SALTAR", "ESPACIO O K"),
                    ("PAUSA", "ESC O P"),
                    ("SILENCIO", "M"),
                    ("P2", "FLECHAS + ENTER + SHIFT"),
                    ("JOYSTICK", "STICK + A/X/RT"),
                    ("TACTIL", "BOTONES EN PANTALLA"),
                ];
                let mut y = 44.0;
                for (k, v) in rows {
                    let kw = font::text(&format!("{}: ", k), 222.0, y, cyan, 1.0);
                    font::text(v, 222.0 + kw + 3.0, y, white, 1.0);
                    y += 10.0;
                }
            }
            1 => {
                if let Some(tex) = crate::art::help_art(1) {
                    framed(&tex, 165.0, 34.0, 150.0, 84.0);
                }
                if let Some(wtex) = crate::art::weapon_icons() {
                    let cw = wtex.width() / WEAPON_DEFS.len() as f32;
                    let chh = wtex.height();
                    for (k, wd) in WEAPON_DEFS.iter().enumerate() {
                        let col = k % 3;
                        let row = k / 3;
                        let gx = 36.0 + col as f32 * 140.0;
                        let gy = 124.0 + row as f32 * 18.0;
                        draw_texture_ex(&wtex, gx, gy, WHITE, DrawTextureParams {
                            source: Some(Rect::new(k as f32 * cw, 0.0, cw, chh)),
                            dest_size: Some(vec2(30.0, 11.0)),
                            ..Default::default()
                        });
                        font::text(wd.name, gx + 33.0, gy + 2.0, rgb(wd.color), 1.0);
                    }
                }
            }
            2 => {
                if let Some(tex) = crate::art::help_art(2) {
                    framed(&tex, 34.0, 40.0, 176.0, 99.0);
                }
                let items = [
                    (0xFFD23F, "VELOCIDAD:", "+35% POR 10 SEG"),
                    (0x2DE2E6, "ESCUDO:", "PROTECCION TOTAL 8 SEG"),
                    (0xFF3D8B, "VIDA EXTRA:", "+1 VIDA (MAX 9)"),
                    (0xE53935, "BOTIQUIN:", "RECUPERA 40 DE VIDA"),
                ];
                let mut y = 46.0;
                for (col, k, v) in items {
                    draw_rectangle(222.0, y + 1.0, 8.0, 5.0, rgb(col));
                    font::text(k, 234.0, y, white, 1.0);
                    font::text(v, 234.0, y + 10.0, muted, 1.0);
                    y += 26.0;
                }
            }
            3 => {
                let powers = [
                    "ABANICO DE 4 BALAS",
                    "-25% DANO Y ESCUDOS LARGOS",
                    "BALAS QUE REBOTAN Y +20% A JEFES",
                    "POTENCIADORES X2 Y +1 VIDA",
                ];
                for i in 0..4 {
                    let col = i % 2;
                    let row = i / 2;
                    let cx = 28.0 + col as f32 * 212.0;
                    let cy = 48.0 + row as f32 * 96.0;
                    let cd = &CHAR_DEFS[i];
                    if let Some(tex) = crate::art::portrait(i) {
                        draw_rectangle(cx - 3.0, cy - 3.0, 124.0, 72.0, rgb(0x05050C));
                        draw_texture_ex(&tex, cx, cy, WHITE, DrawTextureParams {
                            source: Some(Rect::new(16.0, 0.0, 480.0, 288.0)),
                            dest_size: Some(vec2(118.0, 66.0)),
                            ..Default::default()
                        });
                        draw_rectangle_lines(cx - 3.0, cy - 3.0, 124.0, 72.0, 2.0, rgb(0x3C3C7A));
                    }
                    font::text(cd.name, cx + 124.0, cy + 6.0, white, 1.0);
                    font::text_wrap(powers[i], cx + 124.0, cy + 18.0, 82.0, rgb(lighten_hex(cd.color, 0.2)), 1.0, 8.0);
                }
            }
            _ => {
                if let Some(tex) = crate::art::help_art(3) {
                    framed(&tex, 34.0, 40.0, 176.0, 99.0);
                }
                let tips = [
                    "ROMPE CAJAS: ARMAS Y POTENCIADORES",
                    "LOS BARRILES ROJOS EXPLOTAN EN CADENA",
                    "JUNTA LAS 10 MARCAS GENTLE: ABREN GENTLE HQ",
                ];
                let mut y = 46.0;
                for tip in tips {
                    y = font::text_wrap(tip, 222.0, y, 224.0, muted, 1.0, 9.0) + 8.0;
                }
            }
        }
        self.button(60.0, 232.0, 100.0, 18.0, "ANTERIOR", Action::HelpPrev, false, false);
        self.button(170.0, 232.0, 100.0, 18.0, "SIGUIENTE", Action::HelpNext, false, false);
        self.button(320.0, 232.0, 100.0, 18.0, "VOLVER", Action::Back, false, false);
    }

    // ============================================================ RANKING
    fn draw_ranking_ui(&mut self) {
        self.panel(30.0, 6.0, 420.0, 258.0);
        // banner header with the ranking key art
        if let Some(tex) = crate::art::ranking_bg() {
            let tw = tex.width();
            let th = tex.height().max(1.0);
            let a = 420.0 / 56.0;
            let (sx, sy, sw, sh) = if tw / th >= a {
                let cw = th * a;
                ((tw - cw) * 0.5, 0.0, cw, th)
            } else {
                (0.0, 0.0, tw, tw / a)
            };
            draw_texture_ex(&tex, 30.0, 6.0, WHITE, DrawTextureParams {
                source: Some(Rect::new(sx, sy, sw, sh)),
                dest_size: Some(vec2(420.0, 56.0)),
                ..Default::default()
            });
            draw_rectangle(30.0, 6.0, 420.0, 56.0, rgba(0x05050C, 0.45));
        } else {
            draw_rectangle(30.0, 6.0, 420.0, 56.0, rgb(0x14142E));
            draw_rectangle_lines(30.0, 6.0, 420.0, 56.0, 1.0, rgb(0x3C3C7A));
        }
        font::text_oc("RANKING LOCAL", 240.0, 21.0, rgb(0xFFD23F), rgb(0x1A0B2E), 2.0);
        if self.save.ranking.is_empty() {
            font::text_wrap_c("TODAVIA NO HAY PUNTAJES. SALI A LA CALLE Y HACETE UN NOMBRE!", 240.0, 116.0, 300.0, rgb(0xA7A3C9), 1.0, 10.0);
            font::text_c("JUEGA UNA PARTIDA PARA ENTRAR AL TOP 10", 240.0, 156.0, rgba(0x2DE2E6, 0.8), 1.0);
            self.button(70.0, 236.0, 120.0, 18.0, "VOLVER", Action::Back, false, false);
            self.button(290.0, 236.0, 140.0, 18.0, "BORRAR RANKING", Action::ClearRanking, false, false);
            return;
        }
        let new_pos = if self.rank_pos > 0 { self.rank_pos - 1 } else { usize::MAX };
        let pulse = ((self.time * 4.0).sin() * 0.5 + 0.5) as f32;
        // top 3 podium (blocks grow in, staggered: third, second, winner)
        for r in 0..3.min(self.save.ranking.len()) {
            let e = &self.save.ranking[r];
            let (cx, col, h_base) = match r {
                0 => (240.0f32, 0xFFD23Fu32, 50.0f32),
                1 => (118.0, 0xDFE6FF, 36.0),
                _ => (362.0, 0xFFB07A, 27.0),
            };
            let start = 0.05 + (2 - r) as f32 * 0.2;
            let eo = ease_out((self.rank_t - start) / 0.35);
            if eo <= 0.0 {
                continue;
            }
            let h = h_base * eo;
            let top = 156.0 - h;
            let border = if new_pos == r { rgb(mix_hex(0x8A6A1A, 0xFFD23F, pulse)) } else { rgb(0x1A0B2E) };
            draw_rectangle(cx - 35.0, top + 2.0, 74.0, h, rgb(0x05050C));
            draw_rectangle(cx - 37.0, top, 74.0, h, rgba(mix_hex(0x1D1D3D, col, 0.4), eo));
            draw_rectangle_lines(cx - 37.0, top, 74.0, h, 2.0, border);
            font::text_c(&e.name, cx, top - 17.0, rgb(col), 2.0);
            font::text_c(&format!("#{}", r + 1), cx, top + 4.0, rgb(col), 1.0);
            font::text_c(&format!("{}", e.score), cx, top + 15.0, rgba(0xFFFFFF, eo), 1.0);
            if new_pos == r {
                font::text_c("NUEVO", cx, top + 26.0, rgba(0xFFD23F, 0.7 + 0.3 * pulse), 1.0);
            }
            font::text_c(char_def(ALL_CHARS[e.char_idx.min(3)]).name, cx, 160.0, rgba(0xA7A3C9, eo), 1.0);
        }
        // compact rows for ranks 4..10, sliding in from the right
        for i in 3..self.save.ranking.len().min(10) {
            let e = &self.save.ranking[i];
            let eo = ease_out((self.rank_t - 0.25 - i as f32 * 0.04) / 0.35);
            if eo <= 0.0 {
                continue;
            }
            let x = (1.0 - eo) * 40.0;
            let y = 172.0 + (i - 3) as f32 * 9.0;
            let is_new = new_pos == i;
            if is_new {
                draw_rectangle(38.0 + x, y - 2.0, 396.0, 11.0, rgba(0xFFD23F, 0.10 + 0.08 * pulse));
                draw_rectangle_lines(38.0 + x, y - 2.0, 396.0, 11.0, 1.0, rgb(mix_hex(0x8A6A1A, 0xFFD23F, pulse)));
            }
            let col = if is_new { rgb(0xFFD23F) } else { rgb(0xF4F1FF) };
            font::text(&format!("{}", i + 1), 44.0 + x, y, rgba(0xA7A3C9, eo), 1.0);
            font::text(&e.name, 64.0 + x, y, col, 1.0);
            font::text(char_def(ALL_CHARS[e.char_idx.min(3)]).name, 104.0 + x, y, rgba(0xA7A3C9, eo), 1.0);
            font::text(&format!("NIVEL {}", e.level), 216.0 + x, y, rgba(0xA7A3C9, eo), 1.0);
            if is_new {
                draw_rectangle(338.0 + x, y - 1.0, 40.0, 9.0, rgb(0xFFD23F));
                font::text_c("NUEVO", 358.0 + x, y, rgb(0x1A0B2E), 1.0);
            }
            font::text_r(&format!("{}", e.score), 424.0 + x, y, rgb(0xFFD23F), 1.0);
        }
        self.button(70.0, 236.0, 120.0, 18.0, "VOLVER", Action::Back, false, false);
        self.button(290.0, 236.0, 140.0, 18.0, "BORRAR RANKING", Action::ClearRanking, false, false);
    }

    // ============================================================ ACHIEVEMENTS
    fn draw_achievements_ui(&mut self) {
        self.panel(16.0, 6.0, 448.0, 258.0);
        font::text_oc("LOGROS", 240.0, 10.0, rgb(0xFFD23F), rgb(0x1A0B2E), 2.0);
        let unlocked_count = ACHIEVEMENTS.iter().filter(|a| self.save.has_ach(a.id)).count();
        font::text(&format!("{}/10 DESBLOQUEADOS", unlocked_count), 26.0, 28.0, rgb(0x2DE2E6), 1.0);
        draw_rectangle(170.0, 28.0, 140.0, 6.0, rgb(0x0A0A18));
        draw_rectangle(171.0, 29.0, 138.0 * (unlocked_count as f32 / 10.0), 4.0, rgb(0xFFD23F));
        draw_rectangle_lines(170.0, 28.0, 140.0, 6.0, 1.0, rgb(0x3C3C7A));
        for (i, a) in ACHIEVEMENTS.iter().enumerate() {
            let col = i % 2;
            let row = i / 2;
            let x = 26.0 + col as f32 * 218.0;
            let y = 40.0 + row as f32 * 39.0;
            let un = self.save.has_ach(a.id);
            draw_rectangle(x + 2.0, y + 2.0, 212.0, 38.0, rgb(0x05050C));
            draw_rectangle(x, y, 212.0, 38.0, if un { rgba(0x2A2440, 0.95) } else { rgba(0x0A0A18, 0.85) });
            let border = if un {
                let s = ((self.time * 4.0 + i as f32 * 0.7).sin() * 0.5 + 0.5) as f32;
                rgb(mix_hex(0x8A6A1A, 0xFFD23F, s))
            } else {
                rgb(0x23234A)
            };
            draw_rectangle_lines(x, y, 212.0, 38.0, 1.5, border);
            // icon cell i: row = i/4, col = i%4 in the 4x3 sheet
            if let Some(tex) = crate::art::ach_icons() {
                let cw = tex.width() / 4.0;
                let ch = tex.height() / 3.0;
                let tint = if un { WHITE } else { Color::new(0.28, 0.28, 0.36, 1.0) };
                draw_rectangle(x + 3.0, y + 7.0, 30.0, 24.0, rgb(0x05050C));
                draw_texture_ex(&tex, x + 4.0, y + 8.0, tint, DrawTextureParams {
                    source: Some(Rect::new((i % 4) as f32 * cw, (i / 4) as f32 * ch, cw, ch)),
                    dest_size: Some(vec2(28.0, 22.0)),
                    ..Default::default()
                });
            } else {
                draw_rectangle(x + 3.0, y + 7.0, 30.0, 24.0, rgb(0x05050C));
                draw_rectangle_lines(x + 4.0, y + 8.0, 28.0, 22.0, 1.0, rgb(0x23234A));
            }
            font::text(a.name, x + 38.0, y + 5.0, if un { rgb(0xFFD23F) } else { rgb(0x8A86B0) }, 1.0);
            for (li, l) in wrap_full_lines(a.desc, 168.0, 1.0).iter().enumerate() {
                font::text(l, x + 38.0, y + 16.0 + li as f32 * 8.0, if un { rgb(0xB8B4DA) } else { rgb(0x5A5680) }, 1.0);
            }
        }
        self.button(180.0, 236.0, 120.0, 18.0, "VOLVER", Action::Back, false, false);
    }

    // ============================================================ CREDITS
    fn draw_credits_ui(&mut self) {
        self.panel(20.0, 6.0, 440.0, 258.0);
        let y0 = 30.0 - self.credits_scroll;
        // simple manual clipping: skip anything whose top is outside the viewport
        let clip = |y: f32| y >= 26.0 && y <= 226.0;
        let vis = |y: f32, h: f32| y + h >= 26.0 && y <= 226.0;
        let section = |y: f32, name: &str| {
            if clip(y) {
                font::text_c(name, 240.0, y, rgb(0xFFD23F), 1.0);
                draw_rectangle(200.0, y + 9.0, 80.0, 1.0, rgba(0xFFD23F, 0.4));
            }
        };

        // key art + title
        if vis(y0, 112.0) {
            if let Some(tex) = crate::art::title() {
                draw_texture_ex(&tex, 140.0, y0, WHITE, DrawTextureParams {
                    source: Some(Rect::new(16.0, 9.0, 480.0, 270.0)),
                    dest_size: Some(vec2(200.0, 112.0)),
                    ..Default::default()
                });
            }
        }
        if clip(y0 + 118.0) {
            font::text_oc("GENTLE FORCE: BOROUGH BREAKERS", 240.0, y0 + 118.0, rgb(0xFFD23F), rgb(0x1A0B2E), 2.0);
        }
        if clip(y0 + 138.0) {
            font::text_c("RUN & GUN ORIGINAL PARA LA GENTLEMAN GAME JAM", 240.0, y0 + 138.0, rgb(0x2DE2E6), 1.0);
        }

        section(y0 + 166.0, "EL JUEGO");
        let game_lines = [
            "10 NIVELES + 1 SECRETO: GENTLE HQ",
            "15 ARMAS INSPIRADAS EN CALL OF DUTY: MW2",
            "4 HEROES: BUSCADOR, CORE, VERDE Y GENTLEMAN",
            "10 JEFES, 10 ENEMIGOS Y 11 FONDOS ILUSTRADOS",
            "CO-OP DE 2 JUGADORES, JOYSTICK Y CONTROLES TACTILES",
        ];
        for (k, l) in game_lines.iter().enumerate() {
            let y = y0 + 178.0 + k as f32 * 12.0;
            if clip(y) {
                font::text_c(l, 240.0, y, rgb(0xF4F1FF), 1.0);
            }
        }

        section(y0 + 250.0, "COMUNIDAD");
        let community_lines = [
            "GENTLEMAN GAME JAM - COMUNIDAD DE ALAN / GENTLEMAN PROGRAMMING",
            "INSPIRADO EN EL ESPIRITU DE FIGHTING FORCE (PS1, 1997)",
            "PERSONAJES DE PARODIA SIN RELACION CON LAS EMPRESAS REALES",
        ];
        for (k, l) in community_lines.iter().enumerate() {
            let y = y0 + 262.0 + k as f32 * 12.0;
            if clip(y) {
                font::text_c(l, 240.0, y, rgb(0xF4F1FF), 1.0);
            }
        }

        section(y0 + 314.0, "HECHO CON");
        let made_lines = [
            "RUST + MACROQUAD + WEBASSEMBLY",
            "ARTE IA: NANO BANANA 3 VIA GEMINI WEB",
            "MUSICA Y SFX CHIPTUNE SINTETIZADOS EN RUST",
            "DESARROLLADO CON PI + EL ARNES GENTLE (ODD)",
        ];
        for (k, l) in made_lines.iter().enumerate() {
            let y = y0 + 326.0 + k as f32 * 12.0;
            if clip(y) {
                font::text_c(l, 240.0, y, rgb(0xB8B4DA), 1.0);
            }
        }

        // the 4 heroes, side by side
        let py = y0 + 392.0;
        if vis(py, 47.0) {
            for i in 0..4 {
                let x = 100.0 + i as f32 * 72.0;
                draw_rectangle(x - 2.0, py - 2.0, 68.0, 40.0, rgb(0x05050C));
                if let Some(tex) = crate::art::portrait(i) {
                    draw_texture_ex(&tex, x, py, WHITE, DrawTextureParams {
                        source: Some(Rect::new(16.0, 0.0, 480.0, 288.0)),
                        dest_size: Some(vec2(64.0, 36.0)),
                        ..Default::default()
                    });
                }
                draw_rectangle_lines(x - 2.0, py - 2.0, 68.0, 40.0, 1.0, rgb(0x3C3C7A));
                if clip(py + 40.0) {
                    font::text_c(char_def(ALL_CHARS[i]).name, x + 32.0, py + 40.0, rgba(0xA7A3C9, 0.9), 1.0);
                }
            }
        }

        // the 15 weapon icons in one centered row
        let wy = y0 + 464.0;
        if clip(wy - 12.0) {
            font::text_c("EL ARSENAL MW2 (15 ARMAS)", 240.0, wy - 12.0, rgb(0xFFD23F), 1.0);
        }
        if let Some(wtex) = crate::art::weapon_icons() {
            if vis(wy, 8.0) {
                let cw = wtex.width() / WEAPON_DEFS.len() as f32;
                for k in 0..15 {
                    let x = 75.0 + k as f32 * 22.0;
                    draw_texture_ex(&wtex, x, wy, WHITE, DrawTextureParams {
                        source: Some(Rect::new(k as f32 * cw, 0.0, cw, wtex.height())),
                        dest_size: Some(vec2(22.0, 8.0)),
                        ..Default::default()
                    });
                }
            }
        }

        section(y0 + 496.0, "GRACIAS");
        let thanks_lines = [
            ("A TODOS LOS QUE JUEGAN Y PRUEBAN.", rgb(0xF4F1FF)),
            ("SI PERDES LAS TRES VIDAS Y QUERES VOLVER A EMPEZAR,", rgb(0xF4F1FF)),
            ("HICIMOS LAS COSAS BIEN.", rgb(0x2DE2E6)),
            ("LICENCIA MIT - 2026", rgb(0x8A86B0)),
        ];
        for (k, (l, c)) in thanks_lines.iter().enumerate() {
            let y = y0 + 508.0 + k as f32 * 12.0;
            if clip(y) {
                font::text_c(l, 240.0, y, *c, 1.0);
            }
        }

        // scrollbar (right edge of the panel)
        let max = (CREDITS_CONTENT_H - 192.0).max(1.0);
        let thumb_h = (192.0 * (192.0 / CREDITS_CONTENT_H)).max(20.0);
        let thumb_y = 30.0 + (192.0 - thumb_h) * (self.credits_scroll / max).clamp(0.0, 1.0);
        draw_rectangle(451.0, 30.0, 4.0, 192.0, rgba(0x23234A, 0.9));
        draw_rectangle(451.0, thumb_y, 4.0, thumb_h, rgb(0xFFD23F));

        // fixed footer
        self.button(180.0, 236.0, 120.0, 18.0, "VOLVER", Action::Back, false, false);
        font::text("ARRIBA/ABAJO: DESPLAZAR", 30.0, 241.0, rgba(0x8A86B0, 0.9), 1.0);
    }

    // ============================================================ PAUSE
    fn draw_pause_ui(&mut self) {
        self.dim(0.74);
        self.panel(100.0, 32.0, 280.0, 206.0);
        font::text_oc("PAUSA", 240.0, 42.0, rgb(0xFFD23F), rgb(0x1A0B2E), 2.0);
        font::text_c(&format!("NIVEL {}: {} · PUNTOS {}", self.level_index + 1, self.level.name, self.score), 240.0, 64.0, rgb(0x2DE2E6), 1.0);
        self.button(140.0, 78.0, 200.0, 18.0, "CONTINUAR", Action::Resume, true, false);
        self.button(140.0, 100.0, 200.0, 18.0, "REINICIAR NIVEL", Action::RestartLevel, false, false);
        self.button(140.0, 122.0, 200.0, 18.0, "CONTROLES", Action::GoHelp, false, false);
        let mute_label = if self.save.muted { "SONIDO: OFF" } else { "SONIDO: ON" };
        self.button(140.0, 144.0, 200.0, 18.0, mute_label, Action::ToggleMute, false, false);
        self.button(140.0, 166.0, 200.0, 18.0, "SALIR AL MENU", Action::QuitTitle, false, false);
        font::text_c("ESC / P: CONTINUAR", 240.0, 200.0, rgba(0xA7A3C9, 0.9), 1.0);
    }

    // ============================================================ LEVEL CLEAR
    fn draw_levelclear_ui(&mut self) {
        // animated key-art strip of the current level across the top, panel below
        if let Some(tex) = crate::art::bg(self.level.theme) {
            let tw = tex.width();
            let th = tex.height().max(1.0);
            let zoom = 1.0 + 0.08 * ease_out(self.clear_t * 0.8);
            let pan = (self.clear_t * 0.9).sin() * 10.0;
            let a = VIEW_W / 120.0;
            let mut sw = tw / zoom;
            let mut sh = sw / a;
            if sh > th {
                sh = th;
                sw = sh * a;
            }
            let sx = ((tw - sw) * 0.5 + pan).clamp(0.0, tw - sw);
            let sy = ((th - sh) * 0.5).min(th - sh);
            draw_texture_ex(&tex, 0.0, 0.0, WHITE, DrawTextureParams {
                source: Some(Rect::new(sx, sy, sw, sh)),
                dest_size: Some(vec2(VIEW_W, 120.0)),
                ..Default::default()
            });
            draw_rectangle(0.0, 0.0, VIEW_W, 120.0, rgba(0x05050C, 0.5));
            draw_rectangle(0.0, 120.0, VIEW_W, VIEW_H - 120.0, rgba(0x05050E, 0.74));
        } else {
            self.dim(0.74);
        }
        self.panel(70.0, 30.0, 340.0, 226.0);
        font::text_oc("NIVEL COMPLETADO", 240.0, 38.0, rgb(0xFFD23F), rgb(0x1A0B2E), 2.0);
        font::text_c(&format!("NIVEL {}: {}", self.level_index + 1, self.level.name), 240.0, 56.0, rgb(0x2DE2E6), 1.0);

        // grade medal (S/A/B/C) with a rotating shine sweep
        let grade = if self.score >= 4000 {
            'S'
        } else if self.score >= 2500 {
            'A'
        } else if self.score >= 1200 {
            'B'
        } else {
            'C'
        };
        let medal_col = match grade {
            'S' => 0xFFD23F,
            'A' => 0xDFE6FF,
            'B' => 0xFFB07A,
            _ => 0x8A86B0,
        };
        let (mx, my) = (108.0f32, 92.0f32);
        draw_circle(mx, my, 16.0, rgb(medal_col));
        draw_circle(mx, my, 11.0, rgb(lighten_hex(medal_col, 0.25)));
        draw_circle_lines(mx, my, 16.0, 2.0, rgb(0x1A0B2E));
        let ang = self.clear_t * 2.0;
        draw_line(mx, my, mx + ang.cos() * 14.0, my + ang.sin() * 14.0, 2.0, rgba(0xFFFFFF, 0.5));
        font::text_oc(&grade.to_string(), mx, my - 10.0, rgb(0x1A0B2E), rgba(0xFFFFFF, 0.85), 3.0);
        font::text_c("RANGO", mx, my + 20.0, rgba(0xA7A3C9, 0.9), 1.0);

        // 3 stars popping in one by one: tag / no-death / S-or-A grade
        let star_earned = [
            self.tag.taken || self.level_tags > 0,
            self.level_deaths == 0,
            grade == 'S' || grade == 'A',
        ];
        for k in 0..3 {
            let start = 0.35 + k as f32 * 0.25;
            let u = ((self.clear_t - start) / 0.3).clamp(0.0, 1.0);
            let pop = if u <= 0.0 { 0.0 } else { ease_out(u) * (1.0 + 0.8 * (u * std::f32::consts::PI).sin() * (1.0 - u)) };
            if pop <= 0.0 {
                continue;
            }
            let (fill, line) = if star_earned[k] {
                (rgb(0xFFD23F), rgba(0xFFFFFF, 0.9))
            } else {
                (rgb(0x23234A), rgb(0x3C3C7A))
            };
            draw_star(150.0 + k as f32 * 35.0, 92.0, 13.0 * pop, fill, line);
        }

        // stats roll up from 0 to the final value, one row at a time
        let stats = [
            ("PUNTUACION", self.score as f32, false),
            ("ENEMIGOS DERROTADOS", self.level_kills as f32, false),
            ("TIEMPO", self.level_time, true),
            ("GRAFITIS SECRETOS", self.level_tags as f32, false),
            ("BONUS DE NIVEL", self.level_bonus as f32, false),
        ];
        for (i, (k, v, is_time)) in stats.iter().enumerate() {
            let start = 0.25 + i as f32 * 0.08;
            let e = ease_out((self.clear_t - start) / 0.6);
            let shown = v * e;
            let text = if *is_time { format!("{:.1}S", shown) } else { format!("{}", shown as i32) };
            let y = 128.0 + i as f32 * 11.0;
            font::text(k, 100.0, y, rgb(0xA7A3C9), 1.0);
            font::text_r(&text, 380.0, y, rgb(0xFFD23F), 1.0);
        }

        // deterministic confetti falling over the panel
        let conf_colors = [0xFFD23F, 0x2DE2E6, 0xFF3D8B, 0x6BFF6B, 0xB967FF];
        if self.clear_t >= 0.2 && self.clear_t <= 3.5 {
            for i in 0..36 {
                let x0 = 74.0 + hashf(i as f32 * 3.31) * 332.0;
                let speed = 55.0 + hashf(i as f32 * 7.7) * 75.0;
                let y = (self.clear_t - 0.2) * speed - hashf(i as f32 * 11.3) * 120.0;
                if y < -6.0 || y > 262.0 {
                    continue;
                }
                let sway = (self.clear_t * 3.0 + i as f32 * 1.7).sin() * 4.0;
                draw_rectangle((x0 + sway).round(), y.round(), 2.0, 4.0, rgba(conf_colors[i % 5], 0.9));
            }
        }

        // next level preview
        let next_idx = (self.level_index + 1).min(9);
        draw_rectangle(98.0, 188.0, 60.0, 32.0, rgb(0x05050C));
        if let Some(tex) = crate::art::bg(self.levels[next_idx].theme) {
            draw_bg_thumb(&tex, 100.0, 190.0, 56.0, 28.0, false);
        } else {
            draw_rectangle(100.0, 190.0, 56.0, 28.0, rgb(0x1D1D3D));
        }
        draw_rectangle_lines(98.0, 188.0, 60.0, 32.0, 1.0, rgb(0x3C3C7A));
        font::text_c(&format!("PROXIMO: NIVEL {}", next_idx + 1), 285.0, 190.0, rgb(0x2DE2E6), 1.0);
        font::text_c(self.levels[next_idx].name, 285.0, 202.0, rgba(0xA7A3C9, 0.9), 1.0);

        self.button(88.0, 228.0, 150.0, 20.0, "SIGUIENTE NIVEL", Action::NextLevel, true, false);
        self.button(246.0, 228.0, 150.0, 20.0, "MENU PRINCIPAL", Action::ToTitle, false, false);
    }

    // ============================================================ INITIALS WIDGET
    fn draw_initials_widget(&mut self, y: f32) {
        font::text_c("TUS INICIALES (FLECHAS + ENTER PARA GUARDAR)", 240.0, y - 12.0, rgb(0xA7A3C9), 1.0);
        for i in 0..3 {
            let x = 240.0 - 62.0 + i as f32 * 44.0;
            let selected = self.initial_slot == i;
            draw_rectangle(x, y, 36.0, 22.0, if selected { rgb(0x0A0A18) } else { rgb(0x15152C) });
            draw_rectangle_lines(x, y, 36.0, 22.0, 2.0, if selected { rgb(0xFFD23F) } else { rgb(0x3C3C7A) });
            let ch = CHARSET[self.save.initials[i].min(CHARSET.len() - 1)] as char;
            font::text_c(&ch.to_string(), x + 18.0, y + 4.0, rgb(if selected { 0xFFD23F } else { 0x2DE2E6 }), 2.0);
            self.ui_buttons.push((Rect::new(x, y, 36.0, 22.0), Action::SetSlot(i)));
            self.button(x, y + 23.0, 36.0, 10.0, "+", Action::InitUp(i), false, false);
            self.button(x, y + 34.0, 36.0, 10.0, "-", Action::InitDown(i), false, false);
        }
    }

    // ============================================================ GAME OVER
    fn draw_gameover_ui(&mut self) {
        self.dim(0.8);
        self.panel(64.0, 16.0, 352.0, 238.0);
        font::text_oc("GAME OVER", 240.0, 26.0, rgb(0xFF4757), rgb(0x2A0810), 2.0);
        font::text_c("EL SINDICATO DEL ASFALTO TE PASO POR ARRIBA... POR AHORA.", 240.0, 46.0, rgb(0xB8B4DA), 1.0);
        let stats = [
            ("PUNTUACION", format!("{}", self.score)),
            ("NIVEL ALCANZADO", if self.level_index >= 10 { "SECRETO".to_string() } else { format!("{} / 10", self.level_index + 1) }),
            ("ENEMIGOS DERROTADOS", format!("{}", self.run_kills)),
            ("TIEMPO TOTAL", format!("{:.1}S", self.run_time)),
        ];
        for (i, (k, v)) in stats.iter().enumerate() {
            let y = 60.0 + i as f32 * 11.0;
            font::text(k, 92.0, y, rgb(0xA7A3C9), 1.0);
            font::text_r(v, 388.0, y, rgb(0xFFD23F), 1.0);
        }
        self.draw_initials_widget(118.0);
        let saved_label = if self.score_saved { "GUARDADO!" } else { "GUARDAR PUNTAJE" };
        self.button(160.0, 180.0, 160.0, 18.0, saved_label, Action::SaveScore, true, self.score_saved);
        if self.score_saved {
            if self.rank_pos > 0 {
                font::text_c(&format!("PUESTO #{} EN EL RANKING LOCAL", self.rank_pos), 240.0, 204.0, rgb(0x6BFF6B), 1.0);
            } else {
                font::text_c("FUERA DEL TOP 10 DEL RANKING", 240.0, 204.0, rgb(0xFFD23F), 1.0);
            }
        } else if self.score <= 0 {
            font::text_c("PUNTAJE 0: NADIE VA A RECORDARTE ASI.", 240.0, 204.0, rgb(0xA7A3C9), 1.0);
        }
        self.button(78.0, 216.0, 150.0, 18.0, "REINTENTAR NIVEL", Action::RetryLevel, false, false);
        self.button(252.0, 216.0, 150.0, 18.0, "MENU PRINCIPAL", Action::ToTitle, false, false);
    }

    // ============================================================ VICTORY
    fn draw_victory_ui(&mut self) {
        self.dim(0.82);
        self.panel(54.0, 6.0, 372.0, 258.0);
        font::text_oc("VICTORIA", 240.0, 18.0, rgb(0xFFD23F), rgb(0x3A1A00), 2.0);
        let y = font::text_wrap_c(STORY_ENDING, 240.0, 40.0, 330.0, rgb(0xF4F1FF), 1.0, 8.0);
        let stats = [
            ("PUNTUACION FINAL", format!("{}", self.score)),
            ("ENEMIGOS DERROTADOS", format!("{}", self.total_kills + self.level_kills)),
            ("TIEMPO TOTAL", format!("{:.1}S", self.run_time)),
            ("PERSONAJE", char_def(ALL_CHARS[self.run_chars[0].min(3)]).name.to_string()),
            ("RESISTENTE", self.save.initials_string()),
        ];
        for (i, (k, v)) in stats.iter().enumerate() {
            let sy = y + 4.0 + i as f32 * 10.0;
            font::text(k, 82.0, sy, rgb(0xA7A3C9), 1.0);
            font::text_r(v, 398.0, sy, rgb(0xFFD23F), 1.0);
        }
        self.draw_initials_widget(y + 72.0);
        let saved_label = if self.score_saved { "GUARDADO!" } else { "GUARDAR PUNTAJE" };
        self.button(160.0, y + 134.0, 160.0, 18.0, saved_label, Action::SaveScore, true, self.score_saved);
        if self.score_saved {
            if self.rank_pos > 0 {
                font::text_c(&format!("PUESTO #{} EN EL RANKING LOCAL", self.rank_pos), 240.0, y + 158.0, rgb(0x6BFF6B), 1.0);
            } else {
                font::text_c("FUERA DEL TOP 10 DEL RANKING", 240.0, y + 158.0, rgb(0xFFD23F), 1.0);
            }
        }
        self.button(140.0, y + 168.0, 200.0, 18.0, "MENU PRINCIPAL", Action::ToTitle, false, false);
    }

    // ============================================================ WORLD DRAW
    fn draw_world(&self) {
        let shake_x = if self.shake > 0.0 { ((self.time * 70.0).sin() * self.shake * 0.5).round() } else { 0.0 };
        let cam = self.cam_x.round() + shake_x;
        self.bg.draw(cam, self.time);
        draw_ground(&self.level, cam, self.time);

        let th = theme(self.level.theme);
        for p in &self.platforms {
            draw_platform(p.x, p.y, p.w, p.h, p.kind, cam, self.time, th);
        }
        for hz in &self.level.hazards {
            draw_hazard(hz.x, hz.y, hz.w, hz.h, hz.kind, cam, self.time);
        }
        for cp in &self.checkpoints {
            if cp.x - cam > -30.0 && cp.x - cam < VIEW_W + 30.0 {
                draw_checkpoint(cp.x - cam, cp.active, self.time);
            }
        }
        if !self.tag.taken {
            draw_tag(self.tag.x - cam, self.tag.y, self.time);
        }
        for b in &self.barrels {
            if b.alive && b.x - cam > -20.0 && b.x - cam < VIEW_W + 20.0 {
                if let Some(tex) = crate::art::barrel() {
                    let bx = (b.x - cam - 8.0).round();
                    let by = (b.y - 22.0).round();
                    let tint = if b.flash > 0.0 { Color::new(2.0, 2.0, 2.0, 1.0) } else { WHITE };
                    draw_texture_ex(&tex, bx, by, tint, DrawTextureParams { dest_size: Some(vec2(16.0, 22.0)), ..Default::default() });
                    if (self.time * 5.0 + b.x).sin() > 0.75 {
                        draw_rectangle((b.x - cam + 3.0).round(), by + 2.0, 2.0, 2.0, rgb(0xFFF3A0));
                    }
                } else {
                    // procedural fallback while art/obj_barrel.png is pending
                    let bx = (b.x - cam - 7.0).round();
                    let by = (b.y - 20.0).round();
                    draw_rectangle(bx, by, 14.0, 20.0, rgb(0x5A1410));
                    draw_rectangle(bx + 1.0, by + 1.0, 12.0, 18.0, rgb(0xC62828));
                    draw_rectangle(bx + 1.0, by + 4.0, 12.0, 2.0, rgb(0x7A1A14));
                    draw_rectangle(bx + 1.0, by + 14.0, 12.0, 2.0, rgb(0x7A1A14));
                    draw_rectangle(bx + 4.0, by + 8.0, 6.0, 5.0, rgb(0xFFD23F));
                    draw_rectangle(bx + 5.0, by + 9.0, 4.0, 3.0, rgb(0x1A1A1A));
                    draw_rectangle(bx + 2.0, by + 2.0, 2.0, 6.0, rgba(0xFFFFFF, 0.25));
                    if (self.time * 5.0 + b.x).sin() > 0.75 {
                        draw_rectangle(bx + 10.0, by + 2.0, 2.0, 2.0, rgb(0xFFF3A0));
                    }
                }
            }
        }
        for c in &self.crates {
            if c.alive && c.x - cam > -20.0 && c.x - cam < VIEW_W + 20.0 {
                draw_crate(c.x - cam, c.y, c.flash > 0.0, self.time);
            }
        }
        for pk in &self.pickups {
            if !pk.taken && pk.x - cam > -24.0 && pk.x - cam < VIEW_W + 24.0 {
                draw_pickup(pk.x - cam, pk.y, pk.drop, self.time, pk.seed);
            }
        }
        // acid puddles
        for p in &self.puddles {
            let px = (p.x - cam - p.w * 0.5).round();
            let pulse = (self.time * 5.0 + p.x * 0.05).sin() * 1.5;
            draw_rectangle(px, GY - 4.0 + pulse, p.w, 6.0, rgba(0x7DFF6B, 0.45));
            draw_rectangle(px + 2.0, GY - 5.0 + pulse, p.w - 4.0, 2.0, rgb(0xB4FF9B));
            let a = (p.t / 3.0).clamp(0.0, 1.0);
            draw_rectangle(px, GY - 8.0 + pulse, p.w, 1.0, rgba(0x7DFF6B, 0.4 * a));
        }
        // telegraph markers
        for m in &self.markers {
            let prog = (m.t / m.delay).clamp(0.0, 1.0);
            let blink = ((self.time * 16.0) as i32) % 2 == 0;
            if m.kind == 0 {
                let px = m.x - cam;
                draw_circle(px, m.y, m.radius * prog, rgba(0xFF3D3D, 0.22));
                draw_circle(px, m.y, m.radius, rgba(0xFF3D3D, 0.0));
                for k in 0..8 {
                    let a = k as f32 * 0.785 + self.time * 2.0;
                    draw_rectangle(px + a.cos() * m.radius - 1.5, m.y + a.sin() * m.radius * 0.5 - 1.5, 3.0, 3.0, if blink { rgb(0xFF3D3D) } else { rgb(0xFFD23F) });
                }
                draw_rectangle(px - 1.0, m.y - 30.0, 2.0, 30.0, rgba(0xFF3D3D, 0.25));
            } else {
                let px = (m.x - cam).round();
                draw_rectangle(px - 6.0, 0.0, 12.0, GY, rgba(0xFF3D3D, 0.10 + 0.10 * prog));
                draw_rectangle(px - 1.0, 0.0, 2.0, GY, rgba(0xFFD23F, if blink { 0.9 } else { 0.4 }));
                draw_rectangle(px - 7.0, GY - 4.0, 14.0, 4.0, rgba(0xFF3D3D, 0.8));
            }
        }
        // beams
        for b in &self.beams {
            let px = (b.x - cam).round();
            let py = b.y.round();
            if b.t < b.telegraph {
                let blink = ((self.time * 18.0) as i32) % 2 == 0;
                let horiz = b.w > b.h;
                if horiz {
                    draw_rectangle(px, py + b.h * 0.5 - 1.0, b.w, 2.0, rgba(0xFF3D3D, if blink { 0.85 } else { 0.35 }));
                } else {
                    draw_rectangle(px + b.w * 0.5 - 1.0, py, 2.0, b.h, rgba(0xFF3D3D, if blink { 0.85 } else { 0.35 }));
                }
            } else if b.t < b.telegraph + b.active {
                let horiz = b.w > b.h;
                if horiz {
                    draw_rectangle(px, py, b.w, b.h, rgba(0xFF3D3D, 0.55));
                    draw_rectangle(px, py + b.h * 0.5 - 2.0, b.w, 4.0, rgb(0xFFD0D0));
                    draw_rectangle(px, py + b.h * 0.5 - 1.0, b.w, 2.0, rgb(0xFFFFFF));
                } else {
                    draw_rectangle(px, py, b.w, b.h, rgba(0xFF3D3D, 0.55));
                    draw_rectangle(px + b.w * 0.5 - 2.0, py, 4.0, b.h, rgb(0xFFD0D0));
                    draw_rectangle(px + b.w * 0.5 - 1.0, py, 2.0, b.h, rgb(0xFFFFFF));
                }
            }
        }

        // enemies
        for e in &self.enemies {
            let ex = e.x - cam;
            if ex < -70.0 || ex > VIEW_W + 70.0 {
                continue;
            }
            let d = EnemyDraw {
                kind: e.kind,
                x: ex,
                y: e.y,
                facing: e.facing,
                state: if e.dead { EST_DEAD } else { e.state },
                t: self.time,
                seed: e.seed,
                flash: e.flash > 0.0,
                dead_t: e.dead_t,
                muzzle: e.muzzle,
                angle: e.angle,
                shield_up: e.shield_up,
            };
            draw_enemy(&d);
            if e.kind == EnemyKind::Sniper && e.state == EST_WINDUP && !e.dead {
                if let Some((_, px, py)) = self.nearest_player(e.x, e.y - 16.0) {
                    draw_line(ex + e.facing as f32 * 12.0, e.y - 20.0, px - cam, py - 18.0, 1.0, rgba(0xFF3D3D, 0.5));
                    draw_circle(px - cam, py - 18.0, 2.0, rgb(0xFF3D3D));
                }
            }
            // tiny hp bar for tough enemies
            if !e.dead && (e.kind == EnemyKind::Brute || e.kind == EnemyKind::Biker || e.kind == EnemyKind::Turret) && e.hp < e.max_hp {
                let def = enemy_def(e.kind);
                let w = 22.0;
                let bx = ex - w * 0.5;
                let by = e.y - def.h - 8.0;
                draw_rectangle(bx, by, w, 3.0, rgb(0x0A0A18));
                draw_rectangle(bx + 1.0, by + 1.0, (w - 2.0) * (e.hp / e.max_hp).max(0.0), 1.0, rgb(0xFF3D5A));
            }
        }

        // boss
        if let Some(b) = &self.boss {
            let target = self.nearest_player(b.x, b.y - b.h * 0.5).map(|(_, x, y)| (x, y));
            draw_boss(b, self.time, cam, target);
        }

        // players
        for p in &self.players {
            if p.out {
                continue;
            }
            let pose = if p.dead {
                POSE_DEAD
            } else if p.hit_flash > 0.12 {
                POSE_HURT
            } else if p.crouching {
                POSE_CROUCH
            } else if !p.on_ground {
                if p.vy < 0.0 { POSE_JUMP } else { POSE_FALL }
            } else if p.vx.abs() > 18.0 {
                POSE_RUN
            } else {
                POSE_IDLE
            };
            let alpha = if p.invuln > 0.0 && !p.dead {
                if ((self.time * 22.0) as i32) % 2 == 0 { 0.35 } else { 1.0 }
            } else {
                1.0
            };
            let o = FighterOpts {
                facing: p.facing,
                pose,
                t: p.anim_t,
                aim: p.aim,
                shooting: p.shooting && !p.dead,
                flash: p.hit_flash > 0.12,
                muzzle: p.muzzle,
                alpha,
                scale: 1.0,
            };
            let mut drew_sprite = false;
            if pose != POSE_DEAD && pose != POSE_HURT {
                // aim-up pose: the AI sprite already raises the gun pointing up, so swap
                // sprites instead of rotating the weapon-icon overlay
                let aiming_up = p.aim.y < -0.35 && !p.crouching;
                let straight_up = aiming_up && p.aim.x.abs() < 0.25;
                let up2_tex = if straight_up { crate::art::sprite_up2(char_index(p.char_id)) } else { None };
                let is_up2 = up2_tex.is_some();
                let up_tex = if aiming_up {
                    if is_up2 { up2_tex } else { crate::art::sprite_up(char_index(p.char_id)) }
                } else {
                    None
                };
                if let Some(tex) = up_tex.or_else(|| crate::art::sprite(char_index(p.char_id))) {
                    let sw = tex.width();
                    let sh = tex.height().max(1.0);
                    // the straight-up sprite is drawn at natural size (body ~41px + raised gun above)
                    let target_h = if is_up2 { sh } else if p.crouching { 29.0 } else { 41.0 };
                    let target_w = sw * (target_h / sh);
                    let bob = if pose == POSE_RUN {
                        -(((self.time * 13.0 + p.id as f32 * 0.7).sin()).abs() * 1.6)
                    } else if pose == POSE_IDLE {
                        (p.anim_t * 3.0).sin() * 0.6
                    } else {
                        0.0
                    };
                    let dx = (p.x - cam - target_w * 0.5).round();
                    let dy = (p.y - target_h + bob).round();
                    // hit flash tints the sprite itself (>1.0 brightens texels toward white)
                    let tint = if p.hit_flash > 0.12 {
                        Color::new(2.4, 2.4, 2.4, alpha)
                    } else {
                        Color::new(1.0, 1.0, 1.0, alpha)
                    };
                    draw_texture_ex(
                        &tex,
                        dx,
                        dy,
                        tint,
                        DrawTextureParams { dest_size: Some(vec2(target_w.round(), target_h.round())), flip_x: p.facing < 0, ..Default::default() },
                    );
                    if p.muzzle > 0.0 {
                        let reach = if p.crouching { 12.0 } else { 14.0 };
                        let my0 = if p.crouching { p.y - 23.0 } else { p.y - 32.0 };
                        let mx = (p.x + if is_up2 { p.facing as f32 * 2.0 } else if p.aim.x != 0.0 { p.aim.x * (reach + 4.0) } else { p.facing as f32 * 4.0 } - cam).round();
                        let my = if is_up2 { (p.y - 56.0).round() } else { (my0 + p.aim.y * 18.0).round() };
                        draw_rectangle(mx - 2.0, my - 2.0, 5.0, 5.0, rgb(0xFFF3A0));
                        draw_rectangle(mx - 1.0, my - 1.0, 3.0, 3.0, rgb(0xFFD23F));
                        draw_rectangle(mx, my, 1.0, 1.0, rgb(0xFFFFFF));
                    }
                    // aiming-down gun overlay: rotate the weapon icon toward p.aim
                    // (world-space, facing-aware, see fire_weapon); aiming up is handled
                    // by the aim-up sprite, so no overlay there
                    if p.aim.y > 0.35 && !p.dead {
                        if let Some(wtex) = crate::art::weapon_icons() {
                            let widx = weapon_index(p.weapon);
                            let cw = wtex.width() / WEAPON_DEFS.len() as f32;
                            let chh = wtex.height();
                            let dw = 26.0;
                            let dh = dw * chh / cw;
                            let angle = p.aim.y.atan2(p.aim.x);
                            let anchor = vec2(p.x - cam + p.facing as f32 * 2.0, if p.crouching { p.y - 21.0 } else { p.y - 31.0 });
                            let center = anchor + p.aim * (dw * 0.5 - 5.0);
                            let (c, s) = (angle.cos(), angle.sin());
                            // draw_texture_ex rotates about the top-left; compensate so the cell rotates about its center
                            let gx = center.x - dw * 0.5 * c + dh * 0.5 * s;
                            let gy = center.y - dw * 0.5 * s - dh * 0.5 * c;
                            draw_texture_ex(&wtex, gx, gy, WHITE, DrawTextureParams {
                                source: Some(Rect::new(widx as f32 * cw, 0.0, cw, chh)),
                                dest_size: Some(vec2(dw, dh)),
                                rotation: angle,
                                ..Default::default()
                            });
                        }
                    }
                    drew_sprite = true;
                }
            }
            if !drew_sprite {
                draw_fighter(p.x - cam, p.y, p.char_id, &o);
            }
            // shield bubble
            if p.shield > 0.0 && !p.dead {
                draw_circle(p.x - cam, p.y - 18.0, 25.0, rgba(0x2DE2E6, 0.16));
                for k in 0..6 {
                    let a = self.time * 3.0 + k as f32 * 1.047;
                    draw_rectangle(p.x - cam + a.cos() * 24.0 - 1.5, p.y - 18.0 + a.sin() * 24.0 - 1.5, 3.0, 3.0, rgba(0x2DE2E6, 0.9));
                }
            }
            if p.speed_t > 0.0 && !p.dead {
                draw_rectangle(p.x - cam - 9.0, p.y - 3.0, 18.0, 2.0, rgba(0xFFD23F, 0.6));
            }
            if self.players.len() > 1 && !p.dead {
                let lab = if p.id == 0 { "P1" } else { "P2" };
                let col = if p.id == 0 { 0xFFD23F } else { 0x2DE2E6 };
                font::text_c(lab, p.x - cam, p.y - 46.0, rgb(col), 1.0);
            }
        }

        // player bullets
        for b in &self.bullets {
            let bx = b.x - cam;
            if b.flame {
                let a = (b.life / 0.34).clamp(0.0, 1.0);
                let s = b.size * (0.6 + a * 0.8);
                draw_circle(bx, b.y, s, rgba(0xFF7A1A, 0.55));
                draw_circle(bx, b.y, s * 0.55, rgba(0xFFE23F, 0.9));
            } else if b.explosive {
                draw_circle(bx, b.y, b.size + 1.0, rgba(0xFF7A1A, 0.4));
                draw_rectangle(bx - 4.0, b.y - 2.0, 8.0, 4.0, rgb(0x3A3A4A));
                draw_rectangle(bx + 2.0, b.y - 1.5, 3.0, 3.0, rgb(0xFF3D5A));
            } else if b.pierce {
                let dx = b.vx * 0.022;
                let dy = b.vy * 0.022;
                draw_line(bx - dx, b.y - dy, bx, b.y, b.size, rgba(b.color, 0.45));
                draw_line(bx - dx * 0.6, b.y - dy * 0.6, bx, b.y, 1.5, rgb(0xFFFFFF));
            } else {
                let tail_x = bx - b.vx * 0.018;
                let tail_y = b.y - b.vy * 0.018;
                draw_line(tail_x, tail_y, bx, b.y, b.size * 0.8, rgba(b.color, 0.45));
                draw_rectangle(bx - b.size * 0.5, b.y - b.size * 0.5, b.size, b.size, rgb(b.color));
                draw_rectangle(bx - 0.5, b.y - 0.5, 1.5, 1.5, rgb(0xFFFFFF));
            }
        }

        // enemy bullets
        for b in &self.ebullets {
            let bx = b.x - cam;
            match b.kind {
                EBKind::Bullet | EBKind::Orb => {
                    draw_circle(bx, b.y, b.radius + 1.5, rgba(b.color, 0.35));
                    draw_circle(bx, b.y, b.radius, rgb(b.color));
                    draw_circle(bx, b.y, b.radius * 0.45, rgb(0xFFFFFF));
                }
                EBKind::Grenade => {
                    draw_circle(bx, b.y, 5.0, rgb(0x1E2A1E));
                    draw_circle(bx, b.y, 2.5, rgb(0x3A5A3A));
                    if ((self.time * 14.0) as i32) % 2 == 0 {
                        draw_circle(bx, b.y - 6.0, 2.5, rgb(0xFF7A1A));
                    }
                }
                EBKind::Wave => {
                    let col = rgb(b.color);
                    draw_rectangle(bx - 8.0, GY - 18.0, 4.0, 12.0, col);
                    draw_rectangle(bx - 4.0, GY - 22.0, 8.0, 18.0, col);
                    draw_rectangle(bx + 4.0, GY - 18.0, 4.0, 12.0, col);
                    draw_rectangle(bx - 2.0, GY - 20.0, 4.0, 10.0, rgba(0xFFFFFF, 0.8));
                }
                EBKind::Mine => {
                    let blink = ((self.time * 10.0) as i32) % 2 == 0;
                    draw_circle(bx, b.y, 7.0, rgb(0x2A2A36));
                    draw_circle(bx, b.y, 4.0, rgb(0x4A4A5A));
                    for k in 0..6 {
                        let a = k as f32 * 1.047;
                        draw_rectangle(bx + a.cos() * 8.0 - 1.0, b.y + a.sin() * 8.0 - 1.0, 2.5, 2.5, rgb(0x8A8A9A));
                    }
                    if blink {
                        draw_circle(bx, b.y - 2.0, 2.0, rgb(0xFF3D3D));
                    }
                }
                EBKind::Saw => {
                    let rot = self.time * 14.0;
                    draw_circle(bx, b.y, 10.0, rgb(0x8A8A9A));
                    draw_circle(bx, b.y, 6.0, rgb(b.color));
                    for k in 0..8 {
                        let a = rot + k as f32 * 0.785;
                        draw_rectangle(bx + a.cos() * 10.0 - 1.5, b.y + a.sin() * 10.0 - 1.5, 3.0, 3.0, rgb(0xD9D9E2));
                    }
                }
                EBKind::Icicle => {
                    draw_rectangle(bx - 2.0, b.y - 10.0, 4.0, 12.0, rgb(0xBFE4FF));
                    draw_rectangle(bx - 1.0, b.y - 6.0, 2.0, 6.0, rgb(0xFFFFFF));
                    draw_triangle(vec2(bx - 3.0, b.y + 2.0), vec2(bx, b.y + 7.0), vec2(bx + 3.0, b.y + 2.0), rgb(0x9AD0FF));
                }
                EBKind::Acid => {
                    draw_circle(bx, b.y, b.radius, rgb(0x7DFF6B));
                    draw_circle(bx - 1.0, b.y - 1.0, b.radius * 0.4, rgb(0xD9FFC8));
                }
            }
        }

        // particles
        for p in &self.particles {
            let a = (p.life / p.max_life).clamp(0.0, 1.0);
            let s = (p.size * (0.4 + 0.6 * a)).max(1.0);
            draw_rectangle((p.x - cam).round(), p.y.round(), s, s, rgba(p.color, a));
        }
        // floating texts
        for t in &self.texts {
            let a = (t.life / 0.9).clamp(0.0, 1.0);
            font::text_c(&t.text, t.x - cam, t.y, rgba(t.color, a), 1.0);
        }

        // arena barrier
        if self.boss_active {
            let ax = (self.level.arena_x() - cam).round();
            draw_rectangle(ax, 0.0, 3.0, VIEW_H, rgba(0xFF3D5A, 0.7));
            for k in 0..12 {
                let yy = ((self.time * 40.0 + k as f32 * 24.0) % 270.0).round();
                draw_rectangle(ax - 2.0, yy, 7.0, 9.0, rgba(0xFFD23F, 0.5));
            }
        }

        // boss intro splash: AI portrait card + name banner
        if self.boss_intro > 0.0 {
            if let Some(b) = &self.boss {
                let a = (self.boss_intro / 0.45).clamp(0.0, 1.0);
                draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, rgba(0x05050E, 0.60 * a));
                if let Some(tex) = crate::art::boss_splash(b.kind) {
                    let cx = 136.0;
                    let cy = 20.0;
                    draw_rectangle(cx - 5.0, cy - 5.0, 218.0, 127.0, rgba(0x05050C, 0.94 * a));
                    draw_rectangle_lines(cx - 5.0, cy - 5.0, 218.0, 127.0, 2.0, rgba(0xFF3D5A, a));
                    draw_texture_ex(&tex, cx, cy, rgba(0xFFFFFF, a), DrawTextureParams { dest_size: Some(vec2(208.0, 117.0)), ..Default::default() });
                    draw_rectangle(0.0, 150.0, VIEW_W, 44.0, rgba(0x05050E, 0.72 * a));
                    draw_rectangle(0.0, 150.0, VIEW_W, 2.0, rgba(0xFF3D5A, a));
                    draw_rectangle(0.0, 192.0, VIEW_W, 2.0, rgba(0xFF3D5A, a));
                    font::text_oc("JEFE", 240.0, 154.0, rgb(0xFF3D5A), rgb(0x000000), 1.0);
                    font::text_oc(b.name, 240.0, 165.0, rgb(0xFFD23F), rgb(0x1A0B2E), 2.0);
                    font::text_c(b.title, 240.0, 183.0, rgb(0x2DE2E6), 1.0);
                } else {
                    draw_rectangle(0.0, 92.0, VIEW_W, 46.0, rgba(0x05050E, 0.82 * a));
                    draw_rectangle(0.0, 92.0, VIEW_W, 2.0, rgba(0xFF3D5A, a));
                    draw_rectangle(0.0, 136.0, VIEW_W, 2.0, rgba(0xFF3D5A, a));
                    font::text_oc("JEFE", 240.0, 96.0, rgb(0xFF3D5A), rgb(0x000000), 1.0);
                    font::text_oc(b.name, 240.0, 108.0, rgb(0xFFD23F), rgb(0x1A0B2E), 2.0);
                    font::text_c(b.title, 240.0, 128.0, rgb(0x2DE2E6), 1.0);
                }
            }
        }
    }

    // ============================================================ HUD
    fn draw_portrait(&self, x: f32, y: f32, id: CharId) {
        // AI art portrait (16x16 with a 1px dark border)
        if let Some(tex) = crate::art::hud_portrait(char_index(id)) {
            draw_texture_ex(&tex, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(16.0, 16.0)), ..Default::default() });
            draw_rectangle_lines(x, y, 16.0, 16.0, 1.0, rgb(0x0A0A18));
            return;
        }
        let pal = char_pal(id);
        draw_rectangle(x, y, 16.0, 16.0, rgb(0x0A0A18));
        draw_rectangle(x + 1.0, y + 1.0, 14.0, 14.0, rgb(pal.top));
        draw_rectangle(x + 3.0, y + 4.0, 10.0, 9.0, rgb(pal.skin));
        draw_rectangle(x + 2.0, y + 2.0, 12.0, 4.0, rgb(pal.hat));
        draw_rectangle(x + 4.0, y + 7.0, 3.0, 2.0, rgb(0x111111));
        draw_rectangle(x + 9.0, y + 7.0, 3.0, 2.0, rgb(0x111111));
        if id == CharId::Gentleman {
            draw_rectangle(x + 8.0, y + 6.0, 4.0, 4.0, rgb(0xFFD23F));
            draw_rectangle(x + 4.0, y + 11.0, 8.0, 2.0, rgb(pal.hair));
        }
        if id == CharId::Google {
            draw_rectangle(x + 3.0, y + 13.0, 3.0, 2.0, rgb(0x4285F4));
            draw_rectangle(x + 6.0, y + 13.0, 3.0, 2.0, rgb(0xEA4335));
            draw_rectangle(x + 9.0, y + 13.0, 3.0, 2.0, rgb(0xFBBC05));
        }
    }

    fn draw_hud(&self) {
        let coop = self.players.len() > 1;
        let bar_h = if coop { 36.0 } else { 22.0 };
        draw_rectangle(0.0, 0.0, VIEW_W, bar_h, rgba(0x0B0B16, 0.86));
        draw_rectangle(0.0, bar_h, VIEW_W, 1.0, rgba(0x3C3C7A, 0.9));

        for (i, p) in self.players.iter().enumerate() {
            let y0 = i as f32 * 18.0;
            let cd = char_def(p.char_id);
            self.draw_portrait(4.0, y0 + 2.0, p.char_id);
            // lives
            let max_show = 6;
            let shown = p.lives.min(max_show);
            for k in 0..shown.max(0) {
                draw_heart(23.0 + k as f32 * 8.0, y0 + 3.0, rgb(0xFF3D8B), 1.0);
            }
            if p.lives > max_show {
                font::text(&format!("X{}", p.lives), 23.0 + max_show as f32 * 8.0 + 1.0, y0 + 3.0, rgb(0xFF3D8B), 1.0);
            }
            // hp bar
            draw_rectangle(23.0, y0 + 11.0, 60.0, 5.0, rgb(0x0A0A18));
            let ratio = (p.hp / p.max_hp).clamp(0.0, 1.0);
            let hp_col = if ratio > 0.5 { 0x6BFF6B } else if ratio > 0.25 { 0xFFD23F } else { 0xFF4757 };
            draw_rectangle(24.0, y0 + 12.0, (58.0 * ratio).round(), 3.0, rgb(hp_col));
            // weapon icon + name + ammo
            let wd = weapon_def(p.weapon);
            if let Some(tex) = crate::art::weapon_icons() {
                let widx = weapon_index(p.weapon);
                let cw = tex.width() / WEAPON_DEFS.len() as f32;
                let chh = tex.height();
                draw_texture_ex(&tex, 88.0, y0 + 4.0, WHITE, DrawTextureParams {
                    source: Some(Rect::new(widx as f32 * cw, 0.0, cw, chh)),
                    dest_size: Some(vec2(28.0, 14.0)),
                    ..Default::default()
                });
            }
            font::text(wd.name, 120.0, y0 + 2.0, rgb(wd.color), 1.0);
            if p.ammo < 0 {
                font::text("INF", 120.0, y0 + 11.0, rgb(0xA7A3C9), 1.0);
            } else {
                font::text(&format!("X{}", p.ammo), 120.0, y0 + 11.0, rgb(0xA7A3C9), 1.0);
            }
            // powerup timers
            let mut px = 200.0;
            if p.shield > 0.0 {
                font::text(&format!("ESC {:.0}", p.shield), px, y0 + 2.0, rgb(0x2DE2E6), 1.0);
                px += 40.0;
            }
            if p.speed_t > 0.0 {
                font::text(&format!("VEL {:.0}", p.speed_t), px, y0 + 2.0, rgb(0xFFD23F), 1.0);
            }
            if !coop {
                font::text(cd.company, 150.0, y0 + 11.0, rgb(cd.color), 1.0);
            }
        }

        // score + level (right side)
        font::text_r(&format!("PUNTOS {}", self.score), 476.0, 2.0, rgb(0xFFD23F), 1.0);
        if self.level_index >= 10 {
            font::text_r(&format!("NIVEL SECRETO · {}", self.level.name), 476.0, 11.0, rgb(0xFF3D8B), 1.0);
        } else {
            font::text_r(&format!("NIVEL {}/10 {}", self.level_index + 1, self.level.name), 476.0, 11.0, rgb(0x2DE2E6), 1.0);
        }
        if coop {
            font::text_r(&format!("TAGS {}", self.level_tags), 476.0, 20.0, rgb(0xB8B4DA), 1.0);
        } else {
            // tag progress readout (saved marks + current level's mark if picked up this run)
            let mut tag_count = self.save.tags.iter().filter(|t| **t).count();
            if self.level_index < 10 && !self.save.tags[self.level_index] && self.tag.taken {
                tag_count += 1;
            }
            font::text(&format!("MARCA {}/10", tag_count), 204.0, 11.0, rgb(if self.tag.taken { 0xFFD23F } else { 0x2DE2E6 }), 1.0);
        }

        // boss bar
        if let Some(b) = &self.boss {
            if !b.dead || b.dead_t < 2.0 {
                let ratio = (b.hp / b.max_hp).clamp(0.0, 1.0);
                draw_rectangle(90.0, 247.0, 300.0, 19.0, rgba(0x0B0B16, 0.82));
                font::text(&format!("{} {}", b.name, if b.kind == BossKind::Kingpin { format!("· FASE {}", b.phase) } else { String::new() }), 96.0, 250.0, rgb(0xFFD23F), 1.0);
                draw_rectangle(96.0, 259.0, 288.0, 6.0, rgb(0x1A0A18));
                draw_rectangle(97.0, 260.0, (286.0 * ratio).round(), 4.0, rgb(0xFF3D5A));
                draw_rectangle(97.0, 260.0, (286.0 * ratio).round(), 1.0, rgb(0xFFB0B8));
                if b.kind == BossKind::Kingpin {
                    draw_rectangle(97.0 + 286.0 * 0.66, 259.0, 1.0, 6.0, rgb(0xFFD23F));
                    draw_rectangle(97.0 + 286.0 * 0.33, 259.0, 1.0, 6.0, rgb(0xFFD23F));
                }
            }
        }

        // first-level control hint
        if self.level_index == 0 && self.level_time < 7.0 && self.screen == Screen::Playing {
            let a = ((7.0 - self.level_time) / 1.5).clamp(0.0, 1.0);
            let msg = if self.touch_mode {
                "BOTONES TACTILES: MOVER, APUNTAR, SALTO Y DISPARO"
            } else {
                "A/D MOVER · W/S APUNTAR · J DISPARAR · ESPACIO SALTAR"
            };
            font::text_oc(msg, 240.0, 238.0, rgba(0xF4F1FF, 0.92 * a), rgba(0x05050E, 0.85 * a), 1.0);
        }
        if self.level_time < 5.0 && self.screen == Screen::Playing {
            let a = ((5.0 - self.level_time) / 1.2).clamp(0.0, 1.0);
            font::text_wrap_c(self.level.intro, 241.0, bar_h + 9.0, 380.0, rgba(0x05050E, 0.8 * a), 1.0, 9.0);
            font::text_wrap_c(self.level.intro, 240.0, bar_h + 8.0, 380.0, rgba(0xFFD23F, a), 1.0, 9.0);
        }
    }

    fn draw_toasts(&mut self) {
        let start_y = if self.players.len() > 1 { 42.0 } else { 28.0 };
        for (i, t) in self.toasts.iter().enumerate() {
            let a = (t.life / 0.4).clamp(0.0, 1.0).min(1.0);
            let y = start_y + i as f32 * 12.0;
            let w = font::text_width(&t.text.to_uppercase(), 1.0) + 12.0;
            draw_rectangle(240.0 - w * 0.5, y - 2.0, w, 11.0, rgba(0x05050E, 0.72 * a));
            draw_rectangle(240.0 - w * 0.5, y - 2.0, 2.0, 11.0, rgba(t.color, a));
            font::text_c(&t.text, 240.0, y, rgba(t.color, a), 1.0);
        }
    }

    // ============================================================ TOUCH CONTROLS
    fn draw_touch_controls(&self) {
        if !self.touch_mode {
            return;
        }
        let st = &self.touch_state;
        let mut btn = |x: f32, y: f32, w: f32, h: f32, label: &str, on: bool, col: u32| {
            draw_rectangle(x, y, w, h, if on { rgba(col, 0.75) } else { rgba(0x141432, 0.55) });
            draw_rectangle_lines(x, y, w, h, 1.5, if on { rgb(0xFFFFFF) } else { rgba(0xFFFFFF, 0.5) });
            font::text_c(label, x + w * 0.5, y + (h - 7.0) * 0.5, rgba(0xFFFFFF, if on { 1.0 } else { 0.85 }), 1.0);
        };
        btn(6.0, 204.0, 38.0, 36.0, "<", st.left, 0x2DE2E6);
        btn(86.0, 204.0, 38.0, 36.0, ">", st.right, 0x2DE2E6);
        btn(46.0, 166.0, 38.0, 36.0, "^", st.up, 0x2DE2E6);
        btn(46.0, 234.0, 38.0, 32.0, "V", st.down, 0x2DE2E6);
        btn(338.0, 196.0, 62.0, 64.0, "SALTO", st.jump, 0xFFD23F);
        btn(404.0, 198.0, 70.0, 66.0, "FUEGO", st.shoot, 0xFF3D8B);
        btn(444.0, 2.0, 32.0, 20.0, "II", st.pause, 0xB967FF);
    }

    // ============================================================ MENU UPDATE / POINTER / ACTIONS
    pub fn update_menu(&mut self, _dt: f32, audio: &mut AudioEngine) {
        let pm = crate::game::pad_mask(0);
        let pad_pressed = pm & !self.pad_mask_prev;
        self.pad_mask_prev = pm;
        if self.screen == Screen::Story {
            if is_key_pressed(KeyCode::Right) || pad_pressed & (1 << 15) != 0 {
                self.activate(Action::StoryNext, audio);
                return;
            }
            if is_key_pressed(KeyCode::Left) || pad_pressed & (1 << 14) != 0 {
                self.activate(Action::StoryPrev, audio);
                return;
            }
        }
        if self.screen == Screen::Help {
            if is_key_pressed(KeyCode::Right) || pad_pressed & (1 << 15) != 0 {
                self.activate(Action::HelpNext, audio);
                return;
            }
            if is_key_pressed(KeyCode::Left) || pad_pressed & (1 << 14) != 0 {
                self.activate(Action::HelpPrev, audio);
                return;
            }
        }
        if self.screen == Screen::Levels {
            if is_key_pressed(KeyCode::Right) || pad_pressed & (1 << 15) != 0 {
                self.activate(Action::LevelPageNext, audio);
                return;
            }
            if is_key_pressed(KeyCode::Left) || pad_pressed & (1 << 14) != 0 {
                self.activate(Action::LevelPagePrev, audio);
                return;
            }
        }
        if self.screen == Screen::Select {
            // Left/Right cycle the hero cards; Up/Down cycle the action buttons (mode, turns, VOLVER,
            // A LA CALLE!); Enter activates the focused item.
            if is_key_pressed(KeyCode::Right) || pad_pressed & (1 << 15) != 0 {
                self.focus = self.select_card_focus(1);
                audio.sfx("menu");
                return;
            }
            if is_key_pressed(KeyCode::Left) || pad_pressed & (1 << 14) != 0 {
                self.focus = self.select_card_focus(-1);
                audio.sfx("menu");
                return;
            }
            if is_key_pressed(KeyCode::Down) || pad_pressed & (1 << 13) != 0 {
                self.focus = self.select_button_focus(1);
                audio.sfx("menu");
                return;
            }
            if is_key_pressed(KeyCode::Up) || pad_pressed & (1 << 12) != 0 {
                self.focus = self.select_button_focus(-1);
                audio.sfx("menu");
                return;
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || pad_pressed & 1 != 0 {
                if let Some((_, act)) = self.ui_buttons.get(self.focus) {
                    let a = *act;
                    self.activate(a, audio);
                }
                return;
            }
            if is_key_pressed(KeyCode::Escape) || pad_pressed & 2 != 0 {
                self.activate(Action::Back, audio);
                return;
            }
        }
        if self.screen == Screen::GameOver || self.screen == Screen::Victory {
            if pad_pressed & (1 << 14) != 0 {
                self.initial_slot = (self.initial_slot + 2) % 3;
                audio.sfx("menu");
            }
            if pad_pressed & (1 << 15) != 0 {
                self.initial_slot = (self.initial_slot + 1) % 3;
                audio.sfx("menu");
            }
            if pad_pressed & (1 << 12) != 0 {
                self.cycle_initial(self.initial_slot, 1);
                audio.sfx("menu");
            }
            if pad_pressed & (1 << 13) != 0 {
                self.cycle_initial(self.initial_slot, -1);
                audio.sfx("menu");
            }
            if pad_pressed & 1 != 0 {
                self.activate(Action::SaveScore, audio);
                return;
            }
            if pad_pressed & 2 != 0 {
                self.activate(Action::ToTitle, audio);
                return;
            }
            if is_key_pressed(KeyCode::Left) {
                self.initial_slot = (self.initial_slot + 2) % 3;
                audio.sfx("menu");
            }
            if is_key_pressed(KeyCode::Right) {
                self.initial_slot = (self.initial_slot + 1) % 3;
                audio.sfx("menu");
            }
            if is_key_pressed(KeyCode::Up) {
                self.cycle_initial(self.initial_slot, 1);
                audio.sfx("menu");
            }
            if is_key_pressed(KeyCode::Down) {
                self.cycle_initial(self.initial_slot, -1);
                audio.sfx("menu");
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                self.activate(Action::SaveScore, audio);
                return;
            }
            if is_key_pressed(KeyCode::Escape) {
                self.activate(Action::ToTitle, audio);
                return;
            }
            return;
        }
        if self.screen == Screen::Paused && (is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) || pad_pressed & (1 << 9) != 0) {
            self.resume(audio);
            return;
        }
        // Credits: Up/Down scroll the reel (update() already applied the motion);
        // don't move button focus while they are held. Enter still activates VOLVER.
        if self.screen == Screen::Credits {
            let scrolling = is_key_down(KeyCode::Up) || is_key_down(KeyCode::Down) || pad_mask(0) & ((1 << 12) | (1 << 13)) != 0;
            if scrolling {
                return;
            }
        }
        let count = self.ui_buttons.len();
        if count == 0 {
            return;
        }
        if self.focus >= count {
            self.focus = 0;
        }
        let pad_next = pad_pressed & ((1 << 13) | (1 << 15)) != 0;
        let pad_prev = pad_pressed & ((1 << 12) | (1 << 14)) != 0;
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::Tab) || pad_next {
            self.focus = self.next_focus(1);
            audio.sfx("menu");
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Left) || pad_prev {
            self.focus = self.next_focus(-1);
            audio.sfx("menu");
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || pad_pressed & 1 != 0 {
            let act = self.ui_buttons[self.focus.min(count - 1)].1;
            self.activate(act, audio);
            return;
        }
        if (is_key_pressed(KeyCode::Escape) || pad_pressed & 2 != 0) && matches!(self.screen, Screen::Levels | Screen::Select | Screen::Help | Screen::Ranking | Screen::Achievements | Screen::Credits) {
            self.activate(Action::Back, audio);
        }
    }

    /// Index range of the four hero cards on the character select screen (1P: 2..6, coop: 4..8).
    fn select_cards_range(&self) -> (usize, usize) {
        let start = if self.coop { 4 } else { 2 };
        (start, start + 4)
    }

    /// Cycle the hero cards with Left/Right (skipping locked cards that were not pushed).
    fn select_card_focus(&self, dir: i32) -> usize {
        let (start, end) = self.select_cards_range();
        let count = self.ui_buttons.len();
        let n = (end - start) as i32;
        let cur = if self.focus >= start && self.focus < end { (self.focus - start) as i32 } else if dir > 0 { -1 } else { 0 };
        for k in 1..=n {
            let idx = ((cur + dir * k).rem_euclid(n)) as usize + start;
            if idx < count {
                return idx;
            }
        }
        start
    }

    /// Cycle the action buttons (mode buttons, P1/P2 turn buttons, VOLVER, A LA CALLE!) with Up/Down.
    fn select_button_focus(&self, dir: i32) -> usize {
        let (start, end) = self.select_cards_range();
        let count = self.ui_buttons.len();
        let mut order: Vec<usize> = (0..start.min(count)).collect();
        order.extend((end.min(count))..count);
        if order.is_empty() {
            return 0;
        }
        if let Some(pos) = order.iter().position(|&i| i == self.focus) {
            return order[((pos as i32 + dir).rem_euclid(order.len() as i32)) as usize];
        }
        // from a card: Down -> first action button after the cards (VOLVER), Up -> last before them
        if dir > 0 {
            order.iter().copied().find(|&i| i >= end).unwrap_or(order[0])
        } else {
            *order.iter().rev().find(|&&i| i < start).unwrap_or(&order[0])
        }
    }

    /// Next/previous keyboard-focusable button, skipping the < > page arrows on the level select
    /// (they are mouse-only; the keyboard flips pages with Left/Right).
    fn next_focus(&self, dir: i32) -> usize {
        let count = self.ui_buttons.len();
        if count == 0 {
            return 0;
        }
        let skip = |i: usize| -> bool {
            self.screen == Screen::Levels && matches!(self.ui_buttons[i].1, Action::LevelPagePrev | Action::LevelPageNext)
        };
        let mut f = self.focus.min(count - 1);
        for _ in 0..count {
            f = ((f as i32 + dir + count as i32) % count as i32) as usize;
            if !skip(f) {
                return f;
            }
        }
        f
    }

    pub fn handle_pointer(&mut self, view: &View, audio: &mut AudioEngine) {
        let mut click: Option<(f32, f32)> = None;
        let (mx, my) = mouse_position();
        let (lx, ly) = view.to_logical(mx, my);
        // hover-focus only when the mouse actually moved: a resting pointer (e.g. where the user
        // last clicked) must never steal the keyboard focus every frame
        let mouse_moved = (lx - self.hover_pos.0).abs() > 1.5 || (ly - self.hover_pos.1).abs() > 1.5;
        self.hover_pos = (lx, ly);
        if is_mouse_button_pressed(MouseButton::Left) {
            click = Some((lx, ly));
        }
        for t in touches() {
            if t.phase == TouchPhase::Started {
                click = Some(view.to_logical(t.position.x, t.position.y));
            }
        }
        if let Some((cx, cy)) = click {
            for i in (0..self.ui_buttons.len()).rev() {
                let (r, act) = self.ui_buttons[i];
                if cx >= r.x && cx <= r.x + r.w && cy >= r.y && cy <= r.y + r.h {
                    self.focus = i;
                    self.activate(act, audio);
                    break;
                }
            }
        } else if self.screen != Screen::Playing && mouse_moved && false {
            // Hover-focus disabled on purpose: a pointer resting over a button (e.g. right after a
            // click) was stealing the keyboard focus every frame and broke arrow/Enter navigation.
            // Mouse users click directly; the focus ring follows the keyboard and clicks only.
            let _ = (lx, ly);
        }
    }

    pub fn cycle_initial(&mut self, slot: usize, delta: i32) {
        let n = CHARSET.len() as i32;
        let cur = self.save.initials[slot.min(2)] as i32;
        self.save.initials[slot.min(2)] = ((cur + delta + n) % n) as usize;
        self.save.save();
    }

    pub fn save_score(&mut self, audio: &mut AudioEngine) {
        if self.score_saved {
            return;
        }
        let name = self.save.initials_string();
        let char_idx = self.run_chars[0];
        let pos = self.save.add_rank(&name, self.score, char_idx, self.level_index + 1);
        self.rank_pos = pos;
        self.score_saved = true;
        self.save.save();
        audio.sfx("select");
    }

    fn start_level_with_run(&mut self, idx: usize, chars: [usize; 2], coop: bool, audio: &mut AudioEngine) {
        self.run_chars = chars;
        self.run_coop = coop;
        self.start_level(idx, audio, false);
    }

    pub fn activate(&mut self, action: Action, audio: &mut AudioEngine) {
        match action {
            Action::None => {}
            Action::Play => {
                self.coop = false;
                self.select_turn = 0;
                if self.pick_p1.is_none() {
                    self.pick_p1 = Some(0);
                }
                self.set_screen(Screen::Select);
                // keyboard focus starts on the first hero card (buttons 0..1 are the mode buttons)
                self.focus = 2;
                audio.sfx("select");
            }
            Action::GoLevels => {
                self.level_page = 0;
                self.set_screen(Screen::Levels);
                // keyboard focus starts on the first level card (buttons 0 and 1 are the < > page arrows)
                self.focus = 2;
                audio.sfx("select");
            }
            Action::GoSelect => {
                self.set_screen(Screen::Select);
                // buttons 0 and 1 are the mode buttons, the four hero cards start at index 2
                self.focus = 2;
                audio.sfx("select");
            }
            Action::GoHelp => {
                self.help_page = 0;
                self.set_screen(Screen::Help);
                audio.sfx("select");
            }
            Action::HelpNext => {
                self.help_page = (self.help_page + 1) % 5;
                audio.sfx("menu");
            }
            Action::HelpPrev => {
                self.help_page = (self.help_page + 4) % 5;
                audio.sfx("menu");
            }
            Action::HelpPage(n) => {
                self.help_page = n.min(4);
                audio.sfx("menu");
            }
            Action::LevelPageNext => {
                self.level_page = (self.level_page + 1) % 2;
                self.focus = 2;
                audio.sfx("menu");
            }
            Action::LevelPagePrev => {
                self.level_page = (self.level_page + 1) % 2;
                self.focus = 2;
                audio.sfx("menu");
            }
            Action::GoRanking => {
                self.set_screen(Screen::Ranking);
                audio.sfx("select");
            }
            Action::GoAchievements => {
                self.set_screen(Screen::Achievements);
                audio.sfx("select");
            }
            Action::GoCredits => {
                self.set_screen(Screen::Credits);
                audio.sfx("select");
            }
            Action::Back => {
                if self.prev_screen == Screen::Paused {
                    self.screen = Screen::Paused;
                    self.focus = 0;
                } else {
                    self.set_screen(Screen::Title);
                }
                audio.sfx("menu");
            }
            Action::StartLevel(i) => {
                let chars = [self.pick_p1.unwrap_or(0), self.pick_p2.unwrap_or(1)];
                self.start_run(i, chars, false, audio);
            }
            Action::SetMode(coop) => {
                self.coop = coop;
                self.select_turn = 0;
                self.pick_p1 = None;
                self.pick_p2 = None;
                audio.sfx("select");
                // 1P: [mode, mode, 4 cards, ...] -> first card is 2; coop adds the two P1/P2 turn buttons
                self.focus = if coop { 4 } else { 2 };
            }
            Action::PickChar(i) => {
                if i == 3 && !self.save.konami {
                    audio.sfx("hurt");
                    return;
                }
                if self.coop {
                    if self.select_turn == 0 {
                        self.pick_p1 = Some(i);
                        self.select_turn = 1;
                    } else {
                        self.pick_p2 = Some(i);
                    }
                } else {
                    self.pick_p1 = Some(i);
                }
                audio.sfx("select");
            }
            Action::SetTurn(t) => {
                if self.coop {
                    self.select_turn = t.min(1);
                    audio.sfx("menu");
                }
            }
            Action::StartRun => {
                if let Some(p1) = self.pick_p1 {
                    let p2 = self.pick_p2.unwrap_or(1);
                    let _ = (p1, p2);
                    if !self.coop || self.pick_p2.is_some() {
                        self.story_start = true;
                        self.story_slide = 0;
                        self.story_t = 0.0;
                        self.set_screen(Screen::Story);
                        audio.sfx("select");
                    }
                }
            }
            Action::GoStory => {
                self.story_start = false;
                self.story_slide = 0;
                self.story_t = 0.0;
                self.set_screen(Screen::Story);
                audio.sfx("select");
            }
            Action::StoryNext => {
                if self.story_slide + 1 < STORY_SLIDES.len() {
                    self.story_slide += 1;
                    self.story_t = 0.0;
                    audio.sfx("select");
                } else if self.story_start {
                    self.activate(Action::BeginRun, audio);
                } else {
                    self.activate(Action::GoSelect, audio);
                }
            }
            Action::StoryPrev => {
                if self.story_slide > 0 {
                    self.story_slide -= 1;
                    self.story_t = 0.0;
                    audio.sfx("menu");
                }
            }
            Action::StorySkip => {
                if self.story_start {
                    self.activate(Action::BeginRun, audio);
                } else {
                    self.activate(Action::GoSelect, audio);
                }
            }
            Action::BeginRun => {
                if let Some(p1) = self.pick_p1 {
                    let p2 = self.pick_p2.unwrap_or(1);
                    self.start_run(0, [p1, p2], self.coop, audio);
                }
            }
            Action::Resume => {
                self.resume(audio);
                audio.sfx("menu");
            }
            Action::RestartLevel => {
                self.restart_level(audio);
            }
            Action::ToggleMute => {
                let m = !audio.muted;
                audio.set_muted(m);
                self.save.muted = m;
                self.save.save();
                audio.sfx("menu");
            }
            Action::QuitTitle => {
                self.quit_to_title(audio);
            }
            Action::NextLevel => {
                if self.level_index < 9 {
                    let idx = self.level_index + 1;
                    let chars = self.run_chars;
                    let coop = self.run_coop;
                    self.start_level_with_run(idx, chars, coop, audio);
                }
            }
            Action::ToTitle => {
                self.quit_to_title(audio);
            }
            Action::RetryLevel => {
                self.restart_level(audio);
            }
            Action::SaveScore => {
                self.save_score(audio);
            }
            Action::ClearRanking => {
                self.save.ranking.clear();
                self.save.save();
                audio.sfx("menu");
            }
            Action::InitUp(slot) => {
                self.cycle_initial(slot, 1);
                audio.sfx("menu");
            }
            Action::InitDown(slot) => {
                self.cycle_initial(slot, -1);
                audio.sfx("menu");
            }
            Action::SetSlot(slot) => {
                self.initial_slot = slot.min(2);
                audio.sfx("menu");
            }
        }
    }
}
