// Core game engine: state machine, players, weapons, enemies, bullets, pickups, camera, HUD.
#![allow(dead_code)]

use macroquad::prelude::*;

use crate::audio::AudioEngine;
use crate::bg::{theme, Bg};
use crate::data::*;
use crate::font;
use crate::gfx::*;
use crate::util::*;

// ============================================================ SAVE DATA
pub const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ";
const SAVE_KEY: &str = "gentleforce_save_v1";

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn gf_storage_get(key_ptr: *const u8, key_len: usize, out_ptr: *mut u8, out_cap: usize) -> i32;
    fn gf_storage_set(key_ptr: *const u8, key_len: usize, val_ptr: *const u8, val_len: usize);
}

#[cfg(target_arch = "wasm32")]
fn store_get(key: &str) -> Option<String> {
    let mut buf = vec![0u8; 16384];
    let n = unsafe { gf_storage_get(key.as_ptr(), key.len(), buf.as_mut_ptr(), buf.len()) };
    if n < 0 {
        None
    } else {
        buf.truncate(n as usize);
        String::from_utf8(buf).ok()
    }
}

#[cfg(target_arch = "wasm32")]
fn store_set(key: &str, val: &str) {
    unsafe { gf_storage_set(key.as_ptr(), key.len(), val.as_ptr(), val.len()); }
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn gf_pad_axis(pad: i32, axis: i32) -> f32;
    fn gf_pad_button(pad: i32, btn: i32) -> i32;
}

/// Left-stick / trigger axis of gamepad `pad` (0.0 when unavailable).
pub fn pad_axis(pad: usize, axis: usize) -> f32 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { gf_pad_axis(pad as i32, axis as i32) }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (pad, axis);
        0.0
    }
}

/// Whether button `btn` of gamepad `pad` is pressed (false when unavailable).
pub fn pad_button(pad: usize, btn: usize) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { gf_pad_button(pad as i32, btn as i32) != 0 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (pad, btn);
        false
    }
}

/// Bitmask of buttons 0..16 currently held on gamepad `pad` (for menu navigation).
pub fn pad_mask(pad: usize) -> u32 {
    let mut m = 0u32;
    for b in 0..16 {
        if pad_button(pad, b) {
            m |= 1 << b;
        }
    }
    m
}

#[cfg(not(target_arch = "wasm32"))]
fn store_get(key: &str) -> Option<String> {
    std::fs::read_to_string(format!("{}.sav", key)).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn store_set(key: &str, val: &str) {
    let _ = std::fs::write(format!("{}.sav", key), val);
}

#[derive(Clone)]
pub struct ScoreEntry {
    pub name: String,
    pub score: i32,
    pub char_idx: usize,
    pub level: usize,
}

#[derive(Clone)]
pub struct SaveData {
    pub unlocked: usize,
    pub konami: bool,
    pub muted: bool,
    pub tags: [bool; 10],
    pub achievements: Vec<String>,
    pub initials: [usize; 3],
    pub ranking: Vec<ScoreEntry>,
}

impl SaveData {
    pub fn fresh() -> Self {
        SaveData { unlocked: 0, konami: false, muted: false, tags: [false; 10], achievements: Vec::new(), initials: [0, 11, 13], ranking: Vec::new() }
    }

    pub fn load() -> Self {
        let mut s = SaveData::fresh();
        if let Some(txt) = store_get(SAVE_KEY) {
            for line in txt.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    match k {
                        "unlocked" => s.unlocked = v.parse::<usize>().unwrap_or(0).min(9),
                        "konami" => s.konami = v == "1",
                        "muted" => s.muted = v == "1",
                        "tags" => {
                            for (i, ch) in v.chars().take(10).enumerate() {
                                s.tags[i] = ch == '1';
                            }
                        }
                        "initials" => {
                            for (i, ch) in v.chars().take(3).enumerate() {
                                if let Some(p) = CHARSET.iter().position(|c| *c == ch as u8) {
                                    s.initials[i] = p;
                                }
                            }
                        }
                        "ach" => {
                            s.achievements = v.split(',').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect();
                        }
                        "rank" => {
                            s.ranking.clear();
                            for ent in v.split(';') {
                                let parts: Vec<&str> = ent.split(',').collect();
                                if parts.len() == 4 {
                                    if let (Ok(score), Ok(ci), Ok(lv)) = (parts[1].parse::<i32>(), parts[2].parse::<usize>(), parts[3].parse::<usize>()) {
                                        s.ranking.push(ScoreEntry { name: parts[0].to_string(), score, char_idx: ci.min(3), level: lv.min(9) });
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        s
    }

    pub fn save(&self) {
        let mut out = String::new();
        out.push_str(&format!("unlocked={}\nkonami={}\nmuted={}\n", self.unlocked, if self.konami { 1 } else { 0 }, if self.muted { 1 } else { 0 }));
        out.push_str("tags=");
        for t in self.tags {
            out.push(if t { '1' } else { '0' });
        }
        out.push('\n');
        out.push_str("initials=");
        for i in self.initials {
            out.push(CHARSET[(i as usize).min(CHARSET.len() - 1)] as char);
        }
        out.push('\n');
        out.push_str("ach=");
        out.push_str(&self.achievements.join(","));
        out.push('\n');
        out.push_str("rank=");
        let ranks: Vec<String> = self.ranking.iter().map(|r| format!("{},{},{},{}", r.name, r.score, r.char_idx, r.level)).collect();
        out.push_str(&ranks.join(";"));
        store_set(SAVE_KEY, &out);
    }

    pub fn add_rank(&mut self, name: &str, score: i32, char_idx: usize, level: usize) -> usize {
        self.ranking.push(ScoreEntry { name: name.to_string(), score, char_idx, level });
        self.ranking.sort_by(|a, b| b.score.cmp(&a.score));
        self.ranking.truncate(10);
        self.ranking.iter().position(|r| r.name == name && r.score == score && r.char_idx == char_idx).map(|p| p + 1).unwrap_or(0)
    }

    pub fn unlock_ach(&mut self, id: &str) -> bool {
        if self.achievements.iter().any(|a| a == id) {
            false
        } else {
            self.achievements.push(id.to_string());
            true
        }
    }

    pub fn has_ach(&self, id: &str) -> bool {
        self.achievements.iter().any(|a| a == id)
    }

    pub fn initials_string(&self) -> String {
        self.initials.iter().map(|i| CHARSET[(*i).min(CHARSET.len() - 1)] as char).collect()
    }
}

// ============================================================ ENUMS / SMALL TYPES
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    Levels,
    Select,
    Story,
    Help,
    Ranking,
    Achievements,
    Credits,
    Playing,
    Paused,
    LevelClear,
    GameOver,
    Victory,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    None,
    Play,
    GoLevels,
    GoSelect,
    GoStory,
    BeginRun,
    StoryNext,
    StoryPrev,
    StorySkip,
    GoHelp,
    HelpNext,
    HelpPrev,
    HelpPage(usize),
    LevelPageNext,
    LevelPagePrev,
    GoRanking,
    GoAchievements,
    GoCredits,
    Back,
    StartLevel(usize),
    SetMode(bool),
    PickChar(usize),
    SetTurn(usize),
    StartRun,
    Resume,
    RestartLevel,
    ToggleMute,
    QuitTitle,
    NextLevel,
    ToTitle,
    RetryLevel,
    SaveScore,
    ClearRanking,
    InitUp(usize),
    InitDown(usize),
    SetSlot(usize),
}

#[derive(Clone, Copy, Default)]
pub struct TouchBtns {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,
    pub jump_pressed: bool,
    pub shoot: bool,
    pub pause: bool,
    pub pause_pressed: bool,
}

pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump_pressed: bool,
    pub jump_down: bool,
    pub shoot: bool,
}

#[derive(Clone)]
pub struct PlatformRt {
    pub base_x: f32,
    pub base_y: f32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: PlatKind,
    pub dx: f32,
    pub dy: f32,
}

#[derive(Clone)]
pub struct Player {
    pub id: usize,
    pub char_id: CharId,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: i32,
    pub on_ground: bool,
    pub crouching: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub lives: i32,
    pub invuln: f32,
    pub shield: f32,
    pub speed_t: f32,
    pub weapon: WeaponKind,
    pub ammo: i32,
    pub shoot_cd: f32,
    pub aim: Vec2,
    pub shooting: bool,
    pub muzzle: f32,
    pub anim_t: f32,
    pub dead: bool,
    pub dead_t: f32,
    pub out: bool,
    pub jump_prev: bool,
    pub drop_t: f32,
    pub standing_on: i32,
    pub hit_flash: f32,
    pub prev_y: f32,
    pub shoot_anim: f32,
    pub took_damage: bool,
    pub weapons_used: [bool; 15],
}

impl Player {
    pub fn new(id: usize, char_idx: usize, x: f32) -> Player {
        let cid = ALL_CHARS[char_idx.min(3)];
        let cd = char_def(cid);
        Player {
            id,
            char_id: cid,
            x,
            y: GY,
            vx: 0.0,
            vy: 0.0,
            facing: 1,
            on_ground: true,
            crouching: false,
            hp: cd.hp,
            max_hp: cd.hp,
            lives: 3 + cd.starts_life,
            invuln: 0.0,
            shield: 0.0,
            speed_t: 0.0,
            weapon: WeaponKind::Scar,
            ammo: -1,
            shoot_cd: 0.0,
            aim: Vec2::new(1.0, 0.0),
            shooting: false,
            muzzle: 0.0,
            anim_t: 0.0,
            dead: false,
            dead_t: 0.0,
            out: false,
            jump_prev: false,
            drop_t: 0.0,
            standing_on: -1,
            hit_flash: 0.0,
            prev_y: GY,
            shoot_anim: 0.0,
            took_damage: false,
            weapons_used: [false; 15],
        }
    }
    pub fn height(&self) -> f32 {
        if self.crouching { 22.0 } else { 34.0 }
    }
}

#[derive(Clone)]
pub struct Enemy {
    pub uid: u64,
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub facing: i32,
    pub state: u8,
    pub state_t: f32,
    pub cooldown: f32,
    pub flash: f32,
    pub dead_t: f32,
    pub dead: bool,
    pub removed: bool,
    pub seed: f32,
    pub on_ground: bool,
    pub anchored: bool,
    pub angle: f32,
    pub muzzle: f32,
    pub shield_up: bool,
    pub leap_cd: f32,
    pub contact_cd: f32,
    pub burst: i32,
    pub anchor_x: f32,
    pub anchor_y: f32,
}

#[derive(Clone)]
pub struct Bullet {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub dmg: f32,
    pub life: f32,
    pub pierce: bool,
    pub explosive: bool,
    pub flame: bool,
    pub bounce: i32,
    pub color: u32,
    pub size: f32,
    pub radius: f32,
    pub hit: Vec<u64>,
    pub owner_char: CharId,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EBKind {
    Bullet,
    Grenade,
    Wave,
    Mine,
    Saw,
    Icicle,
    Acid,
    Orb,
}

#[derive(Clone)]
pub struct EBullet {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub dmg: f32,
    pub kind: EBKind,
    pub life: f32,
    pub radius: f32,
    pub color: u32,
    pub gravity: f32,
    pub fuse: f32,
    pub bounce: i32,
}

impl EBullet {
    pub fn new(x: f32, y: f32, vx: f32, vy: f32, dmg: f32, kind: EBKind, color: u32, radius: f32) -> EBullet {
        EBullet { x, y, vx, vy, dmg, kind, life: 4.0, radius, color, gravity: 0.0, fuse: 0.0, bounce: 0 }
    }
}

#[derive(Clone)]
pub struct Boss {
    pub kind: BossKind,
    pub name: &'static str,
    pub title: &'static str,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub w: f32,
    pub h: f32,
    pub facing: i32,
    pub phase: i32,
    pub state: u8,
    pub state_t: f32,
    pub timer: f32,
    pub cooldown: f32,
    pub flash: f32,
    pub dead: bool,
    pub dead_t: f32,
    pub invuln: f32,
    pub arena_x: f32,
    pub on_ground: bool,
    pub attack_i: i32,
    pub teleport_i: i32,
    pub ring_angle: f32,
    pub burst: i32,
    pub var: f32,
    pub muzzle: f32,
    pub contact_cd: f32,
    pub summoned: bool,
    pub summoned2: bool,
    pub base_y: f32,
    pub charge_dir: f32,
}

#[derive(Clone, Copy)]
pub struct Beam {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub t: f32,
    pub telegraph: f32,
    pub active: f32,
    pub dmg: f32,
}

#[derive(Clone, Copy)]
pub struct Marker {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub t: f32,
    pub delay: f32,
    pub radius: f32,
    pub dmg: f32,
    pub kind: u8, // 0 explosion, 1 falling icicle
}

#[derive(Clone, Copy)]
pub struct Puddle {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub t: f32,
    pub tick: f32,
}

#[derive(Clone, Copy)]
pub struct Pickup {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub drop: Drop,
    pub seed: f32,
    pub taken: bool,
    pub age: f32,
}

#[derive(Clone, Copy)]
pub struct BarrelRt {
    pub x: f32,
    pub y: f32,
    pub alive: bool,
    pub flash: f32,
}

#[derive(Clone, Copy)]
pub struct Crate {
    pub x: f32,
    pub y: f32,
    pub drop: Drop,
    pub alive: bool,
    pub flash: f32,
}

#[derive(Clone, Copy)]
pub struct CheckpointRt {
    pub x: f32,
    pub active: bool,
}

#[derive(Clone, Copy)]
pub struct TagRt {
    pub x: f32,
    pub y: f32,
    pub taken: bool,
}

#[derive(Clone, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: u32,
    pub grav: f32,
}

pub struct FloatText {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: u32,
    pub life: f32,
}

pub struct Toast {
    pub text: String,
    pub color: u32,
    pub life: f32,
    pub max_life: f32,
}

// ============================================================ GAME
pub struct Game {
    pub screen: Screen,
    pub prev_screen: Screen,
    pub levels: Vec<LevelDef>,
    pub save: SaveData,
    pub title_bg: Bg,

    // menu
    pub focus: usize,
    pub ui_buttons: Vec<(Rect, Action)>,
    pub time: f32,
    pub menu_t: f32,

    // selection
    pub coop: bool,
    pub pick_p1: Option<usize>,
    pub pick_p2: Option<usize>,
    pub select_turn: usize,
    pub start_level_idx: usize,
    pub story_start: bool,
    pub story_slide: usize,
    pub story_t: f32,
    pub help_page: usize,
    pub level_page: usize,

    // run
    pub run_coop: bool,
    pub run_chars: [usize; 2],
    pub score: i32,
    pub level_start_score: i32,
    pub run_kills: i32,
    pub run_time: f32,
    pub total_kills: i32,
    pub total_time: f32,
    pub level_index: usize,
    pub level_time: f32,
    pub level_kills: i32,
    pub level_deaths: i32,
    pub level_tags: i32,
    pub level_took_damage: bool,
    pub level_bonus: i32,
    pub level_weapons_used: [bool; 15],

    // playing
    pub level: LevelDef,
    pub bg: Bg,
    pub platforms: Vec<PlatformRt>,
    pub crates: Vec<Crate>,
    pub barrels: Vec<BarrelRt>,
    pub checkpoints: Vec<CheckpointRt>,
    pub tag: TagRt,
    pub spawns_used: Vec<bool>,
    pub players: Vec<Player>,
    pub bullets: Vec<Bullet>,
    pub ebullets: Vec<EBullet>,
    pub enemies: Vec<Enemy>,
    pub boss: Option<Boss>,
    pub beams: Vec<Beam>,
    pub markers: Vec<Marker>,
    pub puddles: Vec<Puddle>,
    pub pickups: Vec<Pickup>,
    pub particles: Vec<Particle>,
    pub texts: Vec<FloatText>,
    pub toasts: Vec<Toast>,
    pub cam_x: f32,
    pub shake: f32,
    pub boss_active: bool,
    pub boss_intro: f32,
    pub respawn_x: f32,
    pub vehicle_t: f32,
    pub next_uid: u64,
    pub flash_screen: f32,

    // touch
    pub touch_mode: bool,
    pub touch_state: TouchBtns,

    // initials / scores
    pub initial_slot: usize,
    pub score_saved: bool,
    pub rank_pos: usize,
    pub name_edit_cd: f32,

    // screen animations (level clear medal, ranking podium, credits autoscroll)
    pub clear_t: f32,
    pub rank_t: f32,
    pub credits_scroll: f32,

    // konami
    pub konami_idx: usize,

    // misc
    pub debug_on: bool,
    pub pad_jump_prev: [bool; 2],
    pub pad_start_prev: bool,
    pub pad_mask_prev: u32,
    /// last mouse position in logical coordinates (hover-focus only applies when the mouse moves)
    pub hover_pos: (f32, f32),
    pub rng: Rng,
    pub rng_ui: Rng,
}

impl Game {
    pub fn new(save: SaveData) -> Self {
        let levels = build_levels();
        let title_bg = Bg::new(&levels[0]);
        let level = levels[0].clone();
        let bg = Bg::new(&level);
        Game {
            screen: Screen::Title,
            prev_screen: Screen::Title,
            levels,
            save,
            title_bg,
            focus: 0,
            ui_buttons: Vec::new(),
            time: 0.0,
            menu_t: 0.0,
            coop: false,
            pick_p1: Some(0),
            pick_p2: None,
            select_turn: 0,
            start_level_idx: 0,
            story_start: false,
            story_slide: 0,
            story_t: 0.0,
            help_page: 0,
            level_page: 0,
            run_coop: false,
            run_chars: [0, 1],
            score: 0,
            level_start_score: 0,
            run_kills: 0,
            run_time: 0.0,
            total_kills: 0,
            total_time: 0.0,
            level_index: 0,
            level_time: 0.0,
            level_kills: 0,
            level_deaths: 0,
            level_tags: 0,
            level_took_damage: false,
            level_bonus: 0,
            level_weapons_used: [false; 15],
            level,
            bg,
            platforms: Vec::new(),
            crates: Vec::new(),
            barrels: Vec::new(),
            checkpoints: Vec::new(),
            tag: TagRt { x: 0.0, y: 0.0, taken: false },
            spawns_used: Vec::new(),
            players: Vec::new(),
            bullets: Vec::new(),
            ebullets: Vec::new(),
            enemies: Vec::new(),
            boss: None,
            beams: Vec::new(),
            markers: Vec::new(),
            puddles: Vec::new(),
            pickups: Vec::new(),
            particles: Vec::new(),
            texts: Vec::new(),
            toasts: Vec::new(),
            cam_x: 0.0,
            shake: 0.0,
            boss_active: false,
            boss_intro: 0.0,
            respawn_x: 40.0,
            vehicle_t: 3.0,
            next_uid: 1,
            flash_screen: 0.0,
            touch_mode: false,
            touch_state: TouchBtns::default(),
            initial_slot: 0,
            score_saved: false,
            rank_pos: 0,
            name_edit_cd: 0.0,
            clear_t: 0.0,
            rank_t: 0.0,
            credits_scroll: 0.0,
            konami_idx: 0,
            debug_on: false,
            pad_jump_prev: [false, false],
            pad_start_prev: false,
            pad_mask_prev: 0,
            hover_pos: (-999.0, -999.0),
            rng: Rng::new(1337),
            rng_ui: Rng::new(4242),
        }
    }

    // ============================================================ SCREEN HELPERS
    pub fn set_screen(&mut self, s: Screen) {
        if s != self.screen {
            self.prev_screen = self.screen;
        }
        self.screen = s;
        self.focus = 0;
        match s {
            Screen::LevelClear => self.clear_t = 0.0,
            Screen::Ranking => self.rank_t = 0.0,
            Screen::Credits => self.credits_scroll = 0.0,
            _ => {}
        }
    }

    pub fn toast(&mut self, text: &str, color: u32) {
        self.toasts.push(Toast { text: text.to_string(), color, life: 2.6, max_life: 2.6 });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn unlock_achievement(&mut self, id: &str, audio: &AudioEngine) {
        if self.save.unlock_ach(id) {
            self.save.save();
            let name = ACHIEVEMENTS.iter().find(|a| a.id == id).map(|a| a.name).unwrap_or(id);
            self.toast(&format!("LOGRO: {}", name), 0xFFD23F);
            audio.sfx("tag");
        }
    }

    // ============================================================ START LEVEL / RUN
    pub fn start_run(&mut self, level_idx: usize, chars: [usize; 2], coop: bool, audio: &mut AudioEngine) {
        self.run_coop = coop;
        self.run_chars = chars;
        self.score = 0;
        self.run_kills = 0;
        self.run_time = 0.0;
        self.total_kills = 0;
        self.total_time = 0.0;
        self.level_weapons_used = [false; 15];
        self.start_level(level_idx, audio, true);
    }

    pub fn start_level(&mut self, level_idx: usize, audio: &mut AudioEngine, reset_run_score: bool) {
        let idx = level_idx.min(self.levels.len() - 1);
        self.level_index = idx;
        self.level = self.levels[idx].clone();
        self.bg = Bg::new(&self.level);
        self.platforms.clear();
        for p in &self.level.platforms {
            self.platforms.push(PlatformRt { base_x: p.x, base_y: p.y, x: p.x, y: p.y, w: p.w, h: p.h, kind: p.kind, dx: 0.0, dy: 0.0 });
        }
        self.crates.clear();
        for c in &self.level.crates {
            self.crates.push(Crate { x: c.x, y: GY, drop: c.drop, alive: true, flash: 0.0 });
        }
        self.barrels.clear();
        for x in &self.level.barrels {
            self.barrels.push(BarrelRt { x: *x, y: GY, alive: true, flash: 0.0 });
        }
        self.checkpoints.clear();
        for x in &self.level.checkpoints {
            self.checkpoints.push(CheckpointRt { x: *x, active: false });
        }
        self.tag = TagRt { x: self.level.tag.0, y: self.level.tag.1, taken: false };
        self.spawns_used = vec![false; self.level.spawns.len()];
        self.bullets.clear();
        self.ebullets.clear();
        self.enemies.clear();
        self.boss = None;
        self.beams.clear();
        self.markers.clear();
        self.puddles.clear();
        self.pickups.clear();
        self.particles.clear();
        self.texts.clear();
        self.toasts.clear();
        self.cam_x = 0.0;
        self.shake = 0.0;
        self.boss_active = false;
        self.boss_intro = 0.0;
        self.respawn_x = 40.0;
        self.vehicle_t = 3.0;
        self.flash_screen = 0.0;
        self.level_time = 0.0;
        self.level_kills = 0;
        self.level_deaths = 0;
        self.level_tags = 0;
        self.level_took_damage = false;
        self.level_bonus = 0;
        self.level_start_score = self.score;
        if reset_run_score {
            self.level_start_score = self.score;
        }
        self.players.clear();
        self.players.push(Player::new(0, self.run_chars[0], 44.0));
        if self.run_coop {
            let mut p2 = Player::new(1, self.run_chars[1], 72.0);
            p2.facing = 1;
            self.players.push(p2);
        }
        self.score_saved = false;
        self.rank_pos = 0;
        self.set_screen(Screen::Playing);
        audio.sfx("select");
    }

    // ============================================================ INPUT
    pub fn read_input(&mut self, pi: usize) -> InputState {
        let coop = self.players.len() > 1;
        let k = |codes: &[KeyCode]| -> bool { codes.iter().any(|c| is_key_down(*c)) };
        let kp = |codes: &[KeyCode]| -> bool { codes.iter().any(|c| is_key_pressed(*c)) };
        let mut st = InputState { left: false, right: false, up: false, down: false, jump_pressed: false, jump_down: false, shoot: false };
        if pi == 0 {
            if !coop {
                st.left = k(&[KeyCode::A, KeyCode::Left]);
                st.right = k(&[KeyCode::D, KeyCode::Right]);
                st.up = k(&[KeyCode::W, KeyCode::Up]);
                st.down = k(&[KeyCode::S, KeyCode::Down]);
                st.jump_down = k(&[KeyCode::Space, KeyCode::K, KeyCode::Z]);
                st.jump_pressed = kp(&[KeyCode::Space, KeyCode::K, KeyCode::Z]);
                st.shoot = k(&[KeyCode::J, KeyCode::X]);
            } else {
                st.left = k(&[KeyCode::A]);
                st.right = k(&[KeyCode::D]);
                st.up = k(&[KeyCode::W]);
                st.down = k(&[KeyCode::S]);
                st.jump_down = k(&[KeyCode::Space, KeyCode::K]);
                st.jump_pressed = kp(&[KeyCode::Space, KeyCode::K]);
                st.shoot = k(&[KeyCode::J]);
            }
            // touch controls
            if self.touch_mode {
                let t = &self.touch_state;
                st.left |= t.left;
                st.right |= t.right;
                st.up |= t.up;
                st.down |= t.down;
                st.shoot |= t.shoot;
                st.jump_down |= t.jump;
                st.jump_pressed |= t.jump_pressed;
            }
        } else {
            st.left = k(&[KeyCode::Left]);
            st.right = k(&[KeyCode::Right]);
            st.up = k(&[KeyCode::Up]);
            st.down = k(&[KeyCode::Down]);
            st.jump_down = k(&[KeyCode::RightShift, KeyCode::Kp0]);
            st.jump_pressed = kp(&[KeyCode::RightShift, KeyCode::Kp0]);
            st.shoot = k(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Slash]);
        }
        // gamepad (pad index = player index; Web Gamepad API bridge)
        let ax = pad_axis(pi, 0);
        let ay = pad_axis(pi, 1);
        st.left |= ax < -0.35 || pad_button(pi, 14);
        st.right |= ax > 0.35 || pad_button(pi, 15);
        st.up |= ay < -0.35 || pad_button(pi, 12);
        st.down |= ay > 0.35 || pad_button(pi, 13);
        st.shoot |= pad_button(pi, 2) || pad_button(pi, 7) || pad_button(pi, 5);
        let pj = pad_button(pi, 0);
        if pj {
            st.jump_down = true;
            if !self.pad_jump_prev[pi.min(1)] {
                st.jump_pressed = true;
            }
        }
        self.pad_jump_prev[pi.min(1)] = pj;
        st
    }

    pub fn update_touch(&mut self, view: &View) {
        let mut st = TouchBtns::default();
        let touches = touches();
        if !touches.is_empty() {
            self.touch_mode = true;
        }
        if self.touch_mode && self.screen == Screen::Playing {
            for t in touches {
                if t.phase == TouchPhase::Ended || t.phase == TouchPhase::Cancelled {
                    continue;
                }
                let (lx, ly) = view.to_logical(t.position.x, t.position.y);
                if lx >= 6.0 && lx <= 44.0 && ly >= 204.0 && ly <= 240.0 {
                    st.left = true;
                }
                if lx >= 86.0 && lx <= 124.0 && ly >= 204.0 && ly <= 240.0 {
                    st.right = true;
                }
                if lx >= 46.0 && lx <= 84.0 && ly >= 166.0 && ly <= 202.0 {
                    st.up = true;
                }
                if lx >= 46.0 && lx <= 84.0 && ly >= 234.0 && ly <= 266.0 {
                    st.down = true;
                }
                if lx >= 404.0 && lx <= 474.0 && ly >= 198.0 && ly <= 264.0 {
                    st.shoot = true;
                }
                if lx >= 338.0 && lx <= 400.0 && ly >= 196.0 && ly <= 260.0 {
                    st.jump = true;
                }
                if lx >= 444.0 && lx <= 476.0 && ly >= 2.0 && ly <= 22.0 {
                    st.pause = true;
                }
            }
        }
        st.jump_pressed = st.jump && !self.touch_state.jump;
        st.pause_pressed = st.pause && !self.touch_state.pause;
        self.touch_state = st;
    }

    pub fn poll_konami(&mut self, audio: &mut AudioEngine) {
        const SEQ: [KeyCode; 10] = [
            KeyCode::Up, KeyCode::Up, KeyCode::Down, KeyCode::Down, KeyCode::Left, KeyCode::Right, KeyCode::Left, KeyCode::Right, KeyCode::B, KeyCode::A,
        ];
        const KEYS: [KeyCode; 6] = [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right, KeyCode::B, KeyCode::A];
        for key in KEYS {
            if is_key_pressed(key) {
                if key == SEQ[self.konami_idx.min(9)] {
                    self.konami_idx += 1;
                    if self.konami_idx >= 10 {
                        self.konami_idx = 0;
                        self.trigger_konami(audio);
                    }
                } else if key == SEQ[0] {
                    self.konami_idx = 1;
                } else {
                    self.konami_idx = 0;
                }
            }
        }
    }

    pub fn trigger_konami(&mut self, audio: &mut AudioEngine) {
        audio.sfx("konami");
        if !self.save.konami {
            self.save.konami = true;
            self.save.unlocked = 9;
            self.save.save();
            self.unlock_achievement("konami", audio);
            self.toast("MODO GENTLEMAN: PERSONAJE SECRETO + TODOS LOS NIVELES", 0x2DE2E6);
            self.flash_screen = 0.5;
        } else {
            self.score += 5000;
            self.toast("KONAMI: +5000 PUNTOS", 0xFFD23F);
            self.flash_screen = 0.3;
        }
    }

    // ============================================================ MAIN UPDATE
    pub fn update(&mut self, dt: f32, audio: &mut AudioEngine, view: &View) {
        self.time += dt;
        self.menu_t += dt;
        if self.screen == Screen::Story {
            self.story_t += dt;
        }
        self.flash_screen = (self.flash_screen - dt).max(0.0);
        self.poll_konami(audio);
        if is_key_pressed(KeyCode::F10) {
            self.debug_on = !self.debug_on;
        }
        self.update_touch(view);
        if self.touch_state.pause_pressed && self.screen == Screen::Playing {
            self.pause(audio);
            return;
        }
        match self.screen {
            Screen::Playing => self.update_playing(dt, audio),
            Screen::LevelClear => {
                self.clear_t += dt;
                self.update_menu(dt, audio);
            }
            Screen::Ranking => {
                self.rank_t += dt;
                self.update_menu(dt, audio);
            }
            Screen::Credits => {
                // gentle auto-scroll, arrow keys (held) scroll faster
                self.credits_scroll += dt * 16.0;
                if is_key_down(KeyCode::Up) || pad_mask(0) & (1 << 12) != 0 {
                    self.credits_scroll -= 140.0 * dt;
                }
                if is_key_down(KeyCode::Down) || pad_mask(0) & (1 << 13) != 0 {
                    self.credits_scroll += 140.0 * dt;
                }
                self.credits_scroll = self.credits_scroll.clamp(0.0, (CREDITS_CONTENT_H - 192.0).max(0.0));
                self.update_menu(dt, audio);
            }
            _ => self.update_menu(dt, audio),
        }
        self.sync_music(audio);
    }

    pub fn sync_music(&mut self, audio: &mut AudioEngine) {
        let wanted: Option<MusicId> = match self.screen {
            Screen::Title | Screen::Levels | Screen::Select | Screen::Story | Screen::Help | Screen::Ranking | Screen::Achievements | Screen::Credits => Some(MusicId::Title),
            Screen::Playing => {
                if self.boss_active {
                    Some(self.level.boss_music)
                } else {
                    Some(self.level.music)
                }
            }
            _ => None,
        };
        let current_is_playing = audio.current == wanted && audio.playing;
        if wanted == audio.current && (current_is_playing || wanted.is_none()) {
            return;
        }
        match wanted {
            Some(id) => audio.play_music(id),
            None => audio.pause_music(),
        }
    }

    pub fn pause(&mut self, _audio: &mut AudioEngine) {
        if self.screen == Screen::Playing {
            self.screen = Screen::Paused;
            self.focus = 0;
            self.pad_mask_prev = pad_mask(0);
        }
    }

    pub fn resume(&mut self, _audio: &mut AudioEngine) {
        if self.screen == Screen::Paused {
            self.screen = Screen::Playing;
        }
    }

    // ============================================================ PLAYING UPDATE
    fn update_playing(&mut self, dt: f32, audio: &mut AudioEngine) {
        let pad_start = pad_button(0, 9);
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) || (pad_start && !self.pad_start_prev) {
            self.pad_start_prev = pad_start;
            self.pause(audio);
            return;
        }
        self.pad_start_prev = pad_start;
        // ---- debug / test keys (undocumented, handy for checking every screen fast) ----
        if is_key_pressed(KeyCode::F4) {
            // debug: matar a un jugador (una vida) para probar respawn en checkpoint
            for pi in 0..self.players.len() {
                if !self.players[pi].out && !self.players[pi].dead {
                    self.players[pi].invuln = 0.0;
                    self.players[pi].shield = 0.0;
                    self.kill_player(pi, false, audio);
                    break;
                }
            }
        }
        if is_key_pressed(KeyCode::F5) {
            // debug: dañar al jefe un 20% de su vida máxima (probar fases)
            let dmg = self.boss.as_ref().map(|b| b.max_hp * 0.2).unwrap_or(0.0);
            if self.boss.is_some() && dmg > 0.0 {
                self.damage_boss(dmg, 0.0, false, audio);
            }
        }
        if is_key_pressed(KeyCode::F6) {
            let tx = self.level.boss_trigger_x() + 30.0;
            self.cam_x = self.level.arena_x();
            for p in self.players.iter_mut() {
                if !p.out {
                    p.x = tx;
                    p.y = GY;
                    p.vx = 0.0;
                    p.vy = 0.0;
                }
            }
        }
        if is_key_pressed(KeyCode::F7) {
            let hp = self.boss.as_ref().map(|b| b.hp).unwrap_or(0.0);
            if self.boss.is_some() {
                self.damage_boss(hp + 10.0, 0.0, false, audio);
            }
        }
        if is_key_pressed(KeyCode::F8) {
            for pi in 0..self.players.len() {
                if !self.players[pi].out && !self.players[pi].dead {
                    self.players[pi].lives = 1;
                    self.players[pi].invuln = 0.0;
                    self.kill_player(pi, false, audio);
                }
            }
        }
        if is_key_pressed(KeyCode::F9) {
            self.save.konami = true;
            self.save.unlocked = 9;
            self.save.save();
            self.toast("DEBUG: TODO DESBLOQUEADO", 0xFFD23F);
        }
        self.level_time += dt;
        self.run_time += dt;
        self.total_time += dt;
        self.menu_t += dt;

        // moving platforms
        let t = self.time;
        for p in self.platforms.iter_mut() {
            let (ox, oy) = (p.x, p.y);
            match p.kind {
                PlatKind::MoveX(dist, speed, phase) => p.x = p.base_x + (t * speed + phase).sin() * dist,
                PlatKind::MoveY(dist, speed, phase) => p.y = p.base_y + (t * speed + phase).sin() * dist,
                _ => {}
            }
            p.dx = p.x - ox;
            p.dy = p.y - oy;
        }

        // players
        let n = self.players.len();
        for pi in 0..n {
            self.update_player(pi, dt, audio);
        }

        self.update_camera(dt);

        // boss trigger
        if !self.boss_active {
            let trigger = self.level.boss_trigger_x();
            let any = self.players.iter().any(|p| !p.out && !p.dead && p.x > trigger);
            if any {
                self.start_boss(audio);
            }
        }

        // spawns
        self.spawn_enemies();
        if self.level.vehicles && !self.boss_active {
            self.vehicle_t -= dt;
            if self.vehicle_t <= 0.0 && self.cam_x > 300.0 && self.cam_x < self.level.width - 900.0 {
                let active_bikers = self.enemies.iter().filter(|e| e.kind == EnemyKind::Biker && !e.dead).count();
                if active_bikers < 3 {
                    let bx = self.cam_x + VIEW_W + 40.0;
                    self.spawn_enemy(EnemyKind::Biker, bx, None);
                    self.vehicle_t = 3.6;
                } else {
                    self.vehicle_t = 0.8;
                }
            }
        }

        self.update_enemies(dt, audio);
        if self.boss.is_some() {
            self.update_boss(dt, audio);
        }
        self.update_beams(dt, audio);
        self.update_markers(dt, audio);
        self.update_puddles(dt, audio);
        self.update_bullets(dt, audio);
        self.update_ebullets(dt, audio);
        self.update_pickups(dt, audio);
        self.update_particles(dt);
        // decay hit-flash on world props (crates/barrels) so the tint never sticks
        for c in self.crates.iter_mut() {
            c.flash = (c.flash - dt).max(0.0);
        }
        for b in self.barrels.iter_mut() {
            b.flash = (b.flash - dt).max(0.0);
        }
        self.update_texts(dt);
        self.update_static_hazards(dt, audio);
        self.check_checkpoints(audio);
        self.check_tag(audio);

        // cleanup
        self.enemies.retain(|e| !e.removed);
        self.bullets.retain(|b| b.life > 0.0);
        self.ebullets.retain(|b| b.life > 0.0);
        self.pickups.retain(|p| !p.taken);

        self.shake = (self.shake - dt * 28.0).max(0.0);
        self.boss_intro = (self.boss_intro - dt).max(0.0);

        // boss defeated -> level clear after a short explosion sequence
        let boss_done = match &self.boss {
            Some(b) => b.dead && b.dead_t > 2.2,
            None => false,
        };
        if boss_done {
            self.level_clear(audio);
            return;
        }

        if self.players.iter().all(|p| p.out) {
            self.game_over(audio);
            return;
        }

        if self.score >= 100_000 {
            self.unlock_achievement("high_roller", audio);
        }
    }

    fn update_camera(&mut self, dt: f32) {
        let target = if self.boss_active {
            self.level.arena_x()
        } else {
            let mut minx = f32::MAX;
            let mut maxx = f32::MIN;
            let mut sum = 0.0;
            let mut cnt = 0;
            for p in &self.players {
                if p.out || p.dead {
                    continue;
                }
                minx = minx.min(p.x);
                maxx = maxx.max(p.x);
                sum += p.x;
                cnt += 1;
            }
            if cnt == 0 {
                self.cam_x
            } else {
                let look = if cnt == 1 {
                    let f = self.players.iter().find(|p| !p.out && !p.dead).map(|p| p.facing).unwrap_or(1);
                    f as f32 * 38.0
                } else {
                    0.0
                };
                let focus = sum / cnt as f32 + look;
                let mut c = clampf(focus - VIEW_W * 0.5, 0.0, self.level.width - VIEW_W);
                if cnt > 1 {
                    if maxx - c > VIEW_W - 24.0 {
                        c = maxx - (VIEW_W - 24.0);
                    }
                    if minx - c < 24.0 {
                        c = minx - 24.0;
                    }
                    c = clampf(c, 0.0, self.level.width - VIEW_W);
                }
                c
            }
        };
        let speed = if self.boss_active { 5.0 } else { 8.0 };
        self.cam_x += (target - self.cam_x) * (dt * speed).min(1.0);
    }

    // ============================================================ PLAYER UPDATE
    fn update_player(&mut self, pi: usize, dt: f32, audio: &mut AudioEngine) {
        let mut p = self.players[pi].clone();
        if p.out {
            return;
        }
        p.anim_t += dt;
        if p.dead {
            p.dead_t += dt;
            if p.dead_t > 1.2 {
                if p.lives > 0 {
                    // respawn at checkpoint
                    p.dead = false;
                    p.dead_t = 0.0;
                    p.hp = p.max_hp;
                    p.x = if self.boss_active { self.level.arena_x() + 70.0 + pi as f32 * 28.0 } else { self.respawn_x };
                    p.y = GY;
                    p.vx = 0.0;
                    p.vy = 0.0;
                    p.invuln = 2.5;
                    p.shield = 0.0;
                    p.speed_t = 0.0;
                    p.weapon = WeaponKind::Scar;
                    p.ammo = -1;
                    p.standing_on = -1;
                    p.on_ground = true;
                    p.crouching = false;
                    p.drop_t = 0.0;
                    p.shoot_cd = 0.0;
                    audio.sfx("select");
                }
            }
            self.players[pi] = p;
            return;
        }

        let cd = *char_def(p.char_id);
        let inp = self.read_input(pi);
        let ice = self.level.mechanic == Mechanic::Slippery;
        let lowg = self.level.mechanic == Mechanic::LowGravity;

        p.invuln = (p.invuln - dt).max(0.0);
        p.shield = (p.shield - dt).max(0.0);
        p.speed_t = (p.speed_t - dt).max(0.0);
        p.hit_flash = (p.hit_flash - dt).max(0.0);
        p.muzzle = (p.muzzle - dt).max(0.0);
        p.shoot_anim = (p.shoot_anim - dt).max(0.0);
        p.drop_t = (p.drop_t - dt).max(0.0);
        p.shoot_cd -= dt;

        let dir = (if inp.right { 1.0 } else { 0.0 }) - (if inp.left { 1.0 } else { 0.0 });
        let moving = dir != 0.0;
        let crouch = inp.down && p.on_ground && !inp.up;
        p.crouching = crouch;
        if dir != 0.0 {
            p.facing = if dir > 0.0 { 1 } else { -1 };
        }
        let aim = if inp.up {
            if moving { Vec2::new(dir, -1.0).normalize() } else { Vec2::new(0.0, -1.0) }
        } else if inp.down && !p.on_ground {
            if moving { Vec2::new(dir, 1.0).normalize() } else { Vec2::new(0.0, 1.0) }
        } else {
            Vec2::new(p.facing as f32, 0.0)
        };
        p.aim = aim;
        p.shooting = inp.shoot;

        // horizontal movement
        let speed_mult = if p.speed_t > 0.0 { 1.35 } else { 1.0 };
        let target_v = dir * cd.speed * speed_mult * if crouch { 0.35 } else { 1.0 };
        let accel = if p.on_ground { if ice { 520.0 } else { 2400.0 } } else { 1400.0 };
        if moving {
            p.vx = move_towards(p.vx, target_v, accel * dt);
        } else {
            let fric = if p.on_ground { if ice { 140.0 } else { 2600.0 } } else { 300.0 };
            p.vx = move_towards(p.vx, 0.0, fric * dt);
        }

        // jump
        if inp.jump_pressed && p.on_ground {
            let on_drop = p.standing_on >= 0 && !matches!(self.platforms[p.standing_on as usize].kind, PlatKind::Solid);
            if on_drop && inp.down {
                p.drop_t = 0.25;
                p.on_ground = false;
                p.standing_on = -1;
            } else {
                p.vy = -cd.jump * if lowg { 0.82 } else { 1.0 };
                p.on_ground = false;
                p.standing_on = -1;
                audio.sfx("jump");
            }
        }

        // variable jump height: releasing the jump button early cuts the rise
        if !inp.jump_down && p.vy < -230.0 && !lowg {
            p.vy = -230.0;
        }
        // gravity
        p.vy += self.level.gravity * dt;
        if p.vy > 900.0 {
            p.vy = 900.0;
        }

        // carry with moving platform
        if p.standing_on >= 0 {
            let plat = self.platforms[p.standing_on as usize].clone();
            match plat.kind {
                PlatKind::MoveX(_, _, _) | PlatKind::MoveY(_, _, _) => {
                    p.x += plat.dx;
                    p.y += plat.dy;
                }
                _ => {}
            }
        }

        let half = 7.0;
        let h = p.height();

        // horizontal move + solid collision
        p.x += p.vx * dt;
        for plat in &self.platforms {
            if !matches!(plat.kind, PlatKind::Solid) {
                continue;
            }
            if overlap(p.x - half, p.y - h, half * 2.0, h, plat.x, plat.y, plat.w, plat.h + 6.0) {
                if p.vx > 0.0 {
                    p.x = plat.x - half;
                } else if p.vx < 0.0 {
                    p.x = plat.x + plat.w + half;
                }
                p.vx = 0.0;
            }
        }
        // camera / arena bounds
        let minx = self.cam_x + 10.0 + half;
        let maxx = self.cam_x + VIEW_W - 10.0 - half;
        p.x = clampf(p.x, minx.min(maxx), maxx.max(minx));

        // vertical move + landing
        p.prev_y = p.y;
        p.y += p.vy * dt;
        let prev_bottom = p.prev_y;
        let was_on_ground = p.on_ground;
        p.on_ground = false;
        let mut landed_on = -1;
        // ground segments
        if p.vy >= 0.0 {
            for (a, b) in &self.level.grounds {
                if p.x + half > *a && p.x - half < *b && prev_bottom <= GY + 1.0 && p.y >= GY {
                    p.y = GY;
                    p.vy = 0.0;
                    p.on_ground = true;
                    landed_on = -1;
                    break;
                }
            }
        }
        if !p.on_ground {
            for (idx, plat) in self.platforms.iter().enumerate() {
                if p.x + half <= plat.x + 1.0 || p.x - half >= plat.x + plat.w - 1.0 {
                    continue;
                }
                if matches!(plat.kind, PlatKind::Solid) {
                    // land on top
                    if p.vy >= 0.0 && prev_bottom <= plat.y + 0.6 && p.y >= plat.y {
                        p.y = plat.y;
                        p.vy = 0.0;
                        p.on_ground = true;
                        landed_on = idx as i32;
                        break;
                    }
                    // bump head
                    if p.vy < 0.0 && prev_bottom - h >= plat.y + plat.h + 6.0 - 0.6 && p.y - h <= plat.y + plat.h + 6.0 {
                        p.y = plat.y + plat.h + 6.0 + h;
                        p.vy = 0.0;
                    }
                } else {
                    // one-way platform
                    if p.vy >= 0.0 && p.drop_t <= 0.0 && prev_bottom <= plat.y + 1.2 && p.y >= plat.y {
                        p.y = plat.y;
                        p.vy = 0.0;
                        p.on_ground = true;
                        landed_on = idx as i32;
                        break;
                    }
                }
            }
        }
        p.standing_on = landed_on;
        if p.on_ground && !was_on_ground {
            audio.sfx("land");
        }
        // conveyor belt push
        if p.on_ground && p.standing_on >= 0 {
            if let PlatKind::Conveyor(d) = self.platforms[p.standing_on as usize].kind {
                p.x = clampf(p.x + d * 115.0 * dt, self.cam_x + 10.0 + half, self.cam_x + VIEW_W - 10.0 - half);
            }
        }

        // pit fall
        if p.y > 292.0 {
            self.kill_player(pi, true, audio);
            return;
        }

        // shooting
        if inp.shoot && p.shoot_cd <= 0.0 {
            self.fire_weapon(&mut p, audio);
        }

        // invulnerability blink uses anim_t; nothing else to do
        let _ = &cd;
        self.players[pi] = p;
    }

    fn fire_weapon(&mut self, p: &mut Player, audio: &AudioEngine) {
        let wd = *weapon_def(p.weapon);
        let cd = *char_def(p.char_id);
        let aim = p.aim;
        let base_angle = aim.y.atan2(aim.x);
        // the in-game sprites hold the gun at shoulder height (~80% of the 41px sprite), so the muzzle
        // sits at p.y - 32 standing / p.y - 23 crouching, at the barrel tip
        let (muzzle_y, reach) = if p.crouching { (p.y - 23.0, 12.0) } else { (p.y - 32.0, 14.0) };
        let ox = p.x + if aim.x != 0.0 { aim.x * reach } else { p.facing as f32 * 3.0 };
        let oy = muzzle_y + aim.y * 16.0;

        // Google ability: SCAR-H fires a 4-colour fan
        if p.char_id == CharId::Google && p.weapon == WeaponKind::Scar {
            let offs = [-0.22f32, -0.075, 0.075, 0.22];
            let cols = [0x4285F4u32, 0xEA4335, 0xFBBC05, 0x34A853];
            for i in 0..4 {
                let ang = base_angle + offs[i];
                let sp = wd.speed;
                self.bullets.push(Bullet {
                    x: ox, y: oy, vx: ang.cos() * sp, vy: ang.sin() * sp, dmg: 6.5 * cd.dmg,
                    life: wd.life, pierce: false, explosive: false, flame: false, bounce: cd.bounce,
                    color: cols[i], size: 2.5, radius: 0.0, hit: Vec::new(), owner_char: p.char_id,
                });
            }
        } else {
            let count = wd.count;
            for i in 0..count {
                let off = if wd.flame {
                    (self.rng.next() - 0.5) * wd.spread * 2.0
                } else if count > 1 {
                    (i as f32 - (count as f32 - 1.0) * 0.5) * wd.spread
                } else if wd.spread > 0.0 {
                    // single-shot weapon with a spread cone: random offset within it
                    (self.rng.next() - 0.5) * wd.spread
                } else {
                    0.0
                };
                let ang = base_angle + off;
                let sp = if wd.flame { 250.0 + self.rng.next() * 130.0 } else { wd.speed };
                let life = if wd.flame { wd.life * (0.8 + self.rng.next() * 0.4) } else { wd.life };
                self.bullets.push(Bullet {
                    x: ox, y: oy, vx: ang.cos() * sp, vy: ang.sin() * sp, dmg: wd.dmg * cd.dmg,
                    life, pierce: wd.pierce || wd.flame, explosive: wd.explosive, flame: wd.flame,
                    bounce: wd.bounce + cd.bounce, color: wd.color, size: wd.size, radius: wd.explosive_radius,
                    hit: Vec::new(), owner_char: p.char_id,
                });
            }
        }
        // ammo
        if wd.ammo >= 0 {
            p.ammo -= 1;
            if p.ammo <= 0 {
                p.weapon = WeaponKind::Scar;
                p.ammo = -1;
                self.toast("SIN MUNICION: SCAR-H", 0xFFD23F);
            }
        }
        p.weapons_used[weapon_index(p.weapon)] = true;
        let wi = weapon_index(p.weapon);
        self.level_weapons_used[wi] = true;
        p.shoot_cd = wd.cooldown / cd.fire_rate;
        p.muzzle = 0.06;
        p.shoot_anim = 0.15;
        audio.sfx(wd.sfx);
        if wd.explosive {
            self.shake = self.shake.max(2.5);
            p.vx -= aim.x * 60.0;
        }
        // muzzle smoke particles
        for _ in 0..2 {
            self.particles.push(Particle {
                x: ox, y: oy, vx: aim.x * 30.0 + (self.rng.next() - 0.5) * 30.0, vy: aim.y * 30.0 - 10.0,
                life: 0.15, max_life: 0.15, size: 2.0, color: 0xFFF3A0, grav: 0.0,
            });
        }
    }

    // ============================================================ PLAYER DAMAGE / DEATH
    pub fn hurt_player(&mut self, pi: usize, dmg: f32, from_x: f32, audio: &AudioEngine) {
        let mut p = self.players[pi].clone();
        if p.dead || p.out || p.invuln > 0.0 {
            return;
        }
        if p.shield > 0.0 {
            self.spawn_spark(p.x, p.y - 18.0, 0x2DE2E6);
            return;
        }
        let cd = *char_def(p.char_id);
        let real = dmg * cd.dmg_taken;
        p.hp -= real;
        p.took_damage = true;
        self.level_took_damage = true;
        p.invuln = cd.invuln_time;
        p.hit_flash = 0.18;
        p.vx = sign(p.x - from_x) * 130.0;
        p.vy = -150.0;
        p.on_ground = false;
        self.shake = self.shake.max(5.0);
        audio.sfx("hurt");
        if p.hp <= 0.0 {
            p.hp = 0.0;
            self.players[pi] = p;
            self.kill_player(pi, false, audio);
        } else {
            self.players[pi] = p;
        }
    }

    pub fn kill_player(&mut self, pi: usize, fell: bool, audio: &AudioEngine) {
        let mut p = self.players[pi].clone();
        if p.dead || p.out {
            return;
        }
        p.lives -= 1;
        p.hp = 0.0;
        p.dead = true;
        p.dead_t = 0.0;
        p.shield = 0.0;
        p.speed_t = 0.0;
        p.crouching = false;
        self.level_deaths += 1;
        self.shake = self.shake.max(7.0);
        audio.sfx("death");
        for k in 0..10 {
            let a = k as f32 * 0.628;
            self.particles.push(Particle { x: p.x, y: p.y - 16.0, vx: a.cos() * 90.0, vy: a.sin() * 90.0 - 40.0, life: 0.5, max_life: 0.5, size: 3.0, color: 0xFF3D5A, grav: 300.0 });
        }
        if p.lives <= 0 {
            p.out = true;
            p.dead = false;
        }
        let _ = fell;
        self.players[pi] = p;
    }

    // ============================================================ WEAPON / PICKUPS
    fn spawn_pickup(&mut self, x: f32, y: f32, drop: Drop) {
        self.pickups.push(Pickup { x, y, vy: -170.0, drop, seed: self.rng.range(0.0, 6.0), taken: false, age: 0.0 });
    }

    fn update_pickups(&mut self, dt: f32, audio: &AudioEngine) {
        for i in 0..self.pickups.len() {
            let mut pk = self.pickups[i];
            if pk.taken {
                continue;
            }
            pk.age += dt;
            // fall to ground
            if pk.y < GY - 10.0 {
                pk.vy += 700.0 * dt;
                pk.y += pk.vy * dt;
                if pk.y >= GY - 10.0 {
                    pk.y = GY - 10.0;
                    pk.vy = 0.0;
                }
            }
            // magnet + collect
            for pi in 0..self.players.len() {
                let p = &self.players[pi];
                if p.out || p.dead {
                    continue;
                }
                let dx = p.x - pk.x;
                let dy = (p.y - 18.0) - pk.y;
                let d = (dx * dx + dy * dy).sqrt();
                if d < 46.0 {
                    pk.x += dx * 6.0 * dt;
                    pk.y += dy * 6.0 * dt;
                }
                if d < 16.0 {
                    pk.taken = true;
                    self.apply_pickup(pi, pk.drop, audio);
                    break;
                }
            }
            self.pickups[i] = pk;
        }
    }

    fn apply_pickup(&mut self, pi: usize, drop: Drop, audio: &AudioEngine) {
        let mut p = self.players[pi].clone();
        let cd = *char_def(p.char_id);
        match drop {
            Drop::Weapon(k) => {
                let wd = weapon_def(k);
                p.weapon = k;
                p.ammo = wd.ammo;
                self.toast(&format!("{} · {}", wd.name, wd.cat), wd.color);
                audio.sfx("powerup");
            }
            Drop::Health => {
                p.hp = (p.hp + 40.0).min(p.max_hp);
                self.toast("BOTIQUIN +40 VIDA", 0x6BFF6B);
                audio.sfx("pickup");
            }
            Drop::Speed => {
                p.speed_t = 10.0 * cd.powerup_mult;
                self.toast("VELOCIDAD +35%", 0xFFD23F);
                audio.sfx("powerup");
            }
            Drop::Shield => {
                p.shield = 8.0 * cd.powerup_mult;
                self.toast("ESCUDO ACTIVO", 0x2DE2E6);
                audio.sfx("powerup");
            }
            Drop::Life => {
                p.lives = (p.lives + 1).min(9);
                self.toast("VIDA EXTRA +1", 0x6BFF6B);
                audio.sfx("life");
            }
        }
        self.score += 25;
        self.players[pi] = p;
    }

    fn break_crate(&mut self, ci: usize, audio: &AudioEngine) {
        if ci >= self.crates.len() || !self.crates[ci].alive {
            return;
        }
        let c = self.crates[ci];
        self.crates[ci].alive = false;
        self.spawn_pickup(c.x, c.y - 22.0, c.drop);
        for k in 0..8 {
            let a = k as f32 * 0.785 + self.rng.next();
            self.particles.push(Particle { x: c.x, y: c.y - 9.0, vx: a.cos() * 110.0, vy: a.sin() * 110.0 - 50.0, life: 0.45, max_life: 0.45, size: 3.0, color: 0xA86E36, grav: 420.0 });
        }
        self.score += 50;
        self.level_kills += 0;
        audio.sfx("crate");
    }

    // ============================================================ PARTICLES / TEXT / TOASTS
    fn spawn_spark(&mut self, x: f32, y: f32, color: u32) {
        for _ in 0..4 {
            self.particles.push(Particle { x, y, vx: (self.rng.next() - 0.5) * 150.0, vy: (self.rng.next() - 0.5) * 150.0 - 30.0, life: 0.22, max_life: 0.22, size: 2.0, color, grav: 120.0 });
        }
    }

    pub fn spawn_explosion_fx(&mut self, x: f32, y: f32, radius: f32, big: bool) {
        let n = if big { 26 } else { 16 };
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU + self.rng.next() * 0.5;
            let sp = radius * (1.5 + self.rng.next() * 2.2);
            let col = if i % 3 == 0 { 0xFFD23F } else if i % 3 == 1 { 0xFF7A1A } else { 0xFF3D5A };
            self.particles.push(Particle { x, y, vx: a.cos() * sp, vy: a.sin() * sp - 30.0, life: 0.45 + self.rng.next() * 0.25, max_life: 0.7, size: 3.0 + self.rng.next() * 3.0, color: col, grav: 160.0 });
        }
        // smoke
        for _ in 0..6 {
            self.particles.push(Particle { x: x + (self.rng.next() - 0.5) * 20.0, y: y + (self.rng.next() - 0.5) * 20.0, vx: (self.rng.next() - 0.5) * 30.0, vy: -30.0 - self.rng.next() * 30.0, life: 0.7, max_life: 0.7, size: 5.0, color: 0x3A3A4A, grav: -20.0 });
        }
    }

    fn update_particles(&mut self, dt: f32) {
        for p in self.particles.iter_mut() {
            p.life -= dt;
            p.vy += p.grav * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    fn update_texts(&mut self, dt: f32) {
        for t in self.texts.iter_mut() {
            t.life -= dt;
            t.y -= 26.0 * dt;
        }
        self.texts.retain(|t| t.life > 0.0);
        for t in self.toasts.iter_mut() {
            t.life -= dt;
        }
        self.toasts.retain(|t| t.life > 0.0);
    }

    fn float_text(&mut self, x: f32, y: f32, s: &str, color: u32) {
        self.texts.push(FloatText { x, y, text: s.to_string(), color, life: 0.9 });
    }

    // ============================================================ ENEMIES
    pub fn spawn_enemy(&mut self, kind: EnemyKind, x: f32, y: Option<f32>) -> usize {
        let def = enemy_def(kind);
        let anchored = y.is_some() || matches!(kind, EnemyKind::Sniper | EnemyKind::Turret);
        let fy = y.unwrap_or(GY);
        let e = Enemy {
            uid: self.next_uid,
            kind,
            x,
            y: fy,
            vx: 0.0,
            vy: 0.0,
            hp: def.hp,
            max_hp: def.hp,
            facing: -1,
            state: EST_WALK,
            state_t: 0.0,
            cooldown: 0.7 + (x * 0.013) % 1.1,
            flash: 0.0,
            dead_t: 0.0,
            dead: false,
            removed: false,
            seed: x * 0.37,
            on_ground: true,
            anchored,
            angle: std::f32::consts::PI,
            muzzle: 0.0,
            shield_up: kind == EnemyKind::Brute,
            leap_cd: 0.5,
            contact_cd: 0.0,
            burst: 0,
            anchor_x: x,
            anchor_y: fy,
        };
        self.next_uid += 1;
        self.enemies.push(e);
        self.enemies.len() - 1
    }

    fn spawn_enemies(&mut self) {
        let trigger = self.cam_x + VIEW_W + 70.0;
        for i in 0..self.level.spawns.len() {
            if self.spawns_used[i] {
                continue;
            }
            let sp = self.level.spawns[i];
            if sp.x < trigger && sp.x > self.cam_x - 60.0 {
                self.spawns_used[i] = true;
                self.spawn_enemy(sp.kind, sp.x, sp.y);
            }
        }
    }

    pub fn nearest_player(&self, x: f32, y: f32) -> Option<(usize, f32, f32)> {
        let mut best: Option<(usize, f32, f32, f32)> = None;
        for (i, p) in self.players.iter().enumerate() {
            if p.out || p.dead {
                continue;
            }
            let d = dist(x, y, p.x, p.y - 16.0);
            if best.is_none() || d < best.unwrap().3 {
                best = Some((i, p.x, p.y, d));
            }
        }
        best.map(|b| (b.0, b.1, b.2))
    }

    pub fn spawn_ebullet(&mut self, x: f32, y: f32, vx: f32, vy: f32, dmg: f32, kind: EBKind, color: u32, radius: f32) -> &mut EBullet {
        self.ebullets.push(EBullet::new(x, y, vx, vy, dmg, kind, color, radius));
        self.ebullets.last_mut().unwrap()
    }

    fn update_enemies(&mut self, dt: f32, audio: &AudioEngine) {
        let n = self.enemies.len();
        for i in 0..n {
            let mut e = self.enemies[i].clone();
            if e.dead {
                e.dead_t += dt;
                if e.dead_t > 0.8 {
                    e.removed = true;
                }
                self.enemies[i] = e;
                continue;
            }
            e.flash = (e.flash - dt).max(0.0);
            e.muzzle = (e.muzzle - dt).max(0.0);
            e.contact_cd = (e.contact_cd - dt).max(0.0);
            e.cooldown -= dt;
            let def = *enemy_def(e.kind);
            let target = self.nearest_player(e.x, e.y - 16.0);
            let mut self_destruct = false;

            match e.kind {
                EnemyKind::Thug => {
                    if let Some((pi, tx, ty)) = target {
                        let dx = tx - e.x;
                        let adx = dx.abs();
                        e.facing = if dx >= 0.0 { 1 } else { -1 };
                        match e.state {
                            EST_WINDUP => {
                                e.vx = 0.0;
                                e.state_t -= dt;
                                if e.state_t <= 0.0 {
                                    e.state = EST_ATTACK;
                                    e.state_t = 0.2;
                                    if adx < 34.0 && (ty - e.y).abs() < 42.0 {
                                        self.hurt_player(pi, 12.0, e.x, audio);
                                    }
                                }
                            }
                            EST_ATTACK => {
                                e.vx = 0.0;
                                e.state_t -= dt;
                                if e.state_t <= 0.0 {
                                    e.state = EST_WALK;
                                    e.cooldown = 0.9;
                                }
                            }
                            _ => {
                                e.vx = if adx > 26.0 && adx < 460.0 { e.facing as f32 * def.speed } else { 0.0 };
                                if adx <= 28.0 && e.cooldown <= 0.0 && (ty - e.y).abs() < 46.0 {
                                    e.state = EST_WINDUP;
                                    e.state_t = 0.3;
                                }
                            }
                        }
                    } else {
                        e.vx = 0.0;
                    }
                }
                EnemyKind::Gunner => {
                    if let Some((_pi, tx, ty)) = target {
                        let dx = tx - e.x;
                        let adx = dx.abs();
                        e.facing = if dx >= 0.0 { 1 } else { -1 };
                        if !e.anchored {
                            if adx < 110.0 {
                                e.vx = -e.facing as f32 * def.speed;
                            } else if adx > 190.0 && adx < 480.0 {
                                e.vx = e.facing as f32 * def.speed;
                            } else {
                                e.vx = 0.0;
                            }
                        } else {
                            e.vx = 0.0;
                        }
                        if e.state == EST_ATTACK {
                            e.state_t -= dt;
                            if e.state_t <= 0.0 {
                                e.state = EST_WALK;
                            }
                        }
                        if e.cooldown <= 0.0 && adx < 340.0 && (ty - e.y).abs() < 150.0 {
                            e.state = EST_ATTACK;
                            e.state_t = 0.25;
                            e.muzzle = 0.1;
                            e.cooldown = 1.5;
                            let ox = e.x + e.facing as f32 * 10.0;
                            let oy = e.y - 22.0;
                            let (vx, vy) = aim_vec(ox, oy, tx, ty - 18.0, 235.0);
                            self.spawn_ebullet(ox, oy, vx, vy, 10.0, EBKind::Bullet, 0xFFD23F, 3.0);
                            audio.sfx("shoot");
                        }
                    } else {
                        e.vx = 0.0;
                    }
                }
                EnemyKind::Sniper => {
                    if let Some((_pi, tx, ty)) = target {
                        e.facing = if tx >= e.x { 1 } else { -1 };
                        match e.state {
                            EST_WINDUP => {
                                e.state_t -= dt;
                                if e.state_t <= 0.0 {
                                    e.state = EST_ATTACK;
                                    e.state_t = 0.2;
                                    e.muzzle = 0.1;
                                    let ox = e.x + e.facing as f32 * 12.0;
                                    let oy = e.y - 20.0;
                                    let (vx, vy) = aim_vec(ox, oy, tx, ty - 18.0, 520.0);
                                    self.spawn_ebullet(ox, oy, vx, vy, 16.0, EBKind::Bullet, 0xFF3D3D, 3.5);
                                    audio.sfx("laser");
                                }
                            }
                            EST_ATTACK => {
                                e.state_t -= dt;
                                if e.state_t <= 0.0 {
                                    e.state = EST_WALK;
                                }
                            }
                            _ => {
                                if e.cooldown <= 0.0 && (tx - e.x).abs() < 460.0 {
                                    e.state = EST_WINDUP;
                                    e.state_t = 0.75;
                                    e.cooldown = 2.2;
                                }
                            }
                        }
                    }
                }
                EnemyKind::Drone => {
                    if let Some((_pi, tx, ty)) = target {
                        let desired_x = tx + (self.time * 1.2 + e.seed).sin() * 70.0;
                        let desired_y = (ty - 86.0).max(46.0) + (self.time * 2.0 + e.seed).sin() * 12.0;
                        e.vx = clampf((desired_x - e.x) * 2.0, -def.speed, def.speed);
                        e.vy = clampf((desired_y - e.y) * 2.0, -def.speed, def.speed);
                        e.x += e.vx * dt;
                        e.y += e.vy * dt;
                        e.facing = if tx >= e.x { 1 } else { -1 };
                        if e.cooldown <= 0.0 && (tx - e.x).abs() < 290.0 {
                            e.cooldown = 1.8;
                            e.muzzle = 0.1;
                            let (vx, vy) = aim_vec(e.x, e.y + 4.0, tx, ty - 18.0, 205.0);
                            self.spawn_ebullet(e.x, e.y + 4.0, vx, vy, 8.0, EBKind::Bullet, 0xFF3D8B, 3.0);
                            audio.sfx("shoot");
                        }
                    }
                }
                EnemyKind::Bomber => {
                    if let Some((_pi, tx, ty)) = target {
                        let dx = tx - e.x;
                        let adx = dx.abs();
                        e.facing = if dx >= 0.0 { 1 } else { -1 };
                        if !e.anchored {
                            if adx < 130.0 {
                                e.vx = -e.facing as f32 * def.speed;
                            } else if adx > 220.0 && adx < 480.0 {
                                e.vx = e.facing as f32 * def.speed;
                            } else {
                                e.vx = 0.0;
                            }
                        } else {
                            e.vx = 0.0;
                        }
                        if e.state == EST_WINDUP {
                            e.state_t -= dt;
                            if e.state_t <= 0.0 {
                                e.state = EST_ATTACK;
                                e.state_t = 0.25;
                                e.cooldown = 2.2;
                                let g = 900.0f32;
                                let tf = 0.85f32;
                                let ox = e.x + e.facing as f32 * 8.0;
                                let oy = e.y - 26.0;
                                let vx = (tx - ox) / tf;
                                let vy = ((ty - 8.0 - oy) - 0.5 * g * tf * tf) / tf;
                                let mut eb = EBullet::new(ox, oy, vx, vy, 14.0, EBKind::Grenade, 0xFF7A1A, 5.0);
                                eb.gravity = g;
                                eb.fuse = 1.25;
                                eb.radius = 38.0;
                                self.ebullets.push(eb);
                                audio.sfx("rocket");
                            }
                        } else if e.state == EST_ATTACK {
                            e.state_t -= dt;
                            if e.state_t <= 0.0 {
                                e.state = EST_WALK;
                            }
                        }
                        if e.cooldown <= 0.0 && adx < 420.0 && e.state == EST_WALK {
                            e.state = EST_WINDUP;
                            e.state_t = 0.35;
                        }
                    } else {
                        e.vx = 0.0;
                    }
                }
                EnemyKind::Brute => {
                    if let Some((pi, tx, ty)) = target {
                        let dx = tx - e.x;
                        let adx = dx.abs();
                        e.facing = if dx >= 0.0 { 1 } else { -1 };
                        e.shield_up = true;
                        match e.state {
                            EST_WINDUP => {
                                e.vx = 0.0;
                                e.state_t -= dt;
                                if e.state_t <= 0.0 {
                                    e.state = EST_ATTACK;
                                    e.state_t = 0.3;
                                    if adx < 46.0 && (ty - e.y).abs() < 52.0 {
                                        self.hurt_player(pi, 18.0, e.x, audio);
                                    }
                                }
                            }
                            EST_ATTACK => {
                                e.vx = 0.0;
                                e.state_t -= dt;
                                if e.state_t <= 0.0 {
                                    e.state = EST_WALK;
                                    e.cooldown = 1.5;
                                }
                            }
                            _ => {
                                e.vx = if adx > 34.0 && adx < 500.0 { e.facing as f32 * def.speed } else { 0.0 };
                                if adx <= 38.0 && e.cooldown <= 0.0 && (ty - e.y).abs() < 56.0 {
                                    e.state = EST_WINDUP;
                                    e.state_t = 0.45;
                                }
                            }
                        }
                    } else {
                        e.vx = 0.0;
                    }
                }
                EnemyKind::Turret => {
                    if let Some((_pi, tx, ty)) = target {
                        let ax = tx - e.x;
                        let ay = (ty - 16.0) - (e.y - 13.0);
                        e.angle = ay.atan2(ax);
                        if e.cooldown <= 0.0 && e.burst <= 0 && (tx - e.x).abs() < 380.0 {
                            e.burst = 3;
                            e.cooldown = 2.3;
                            e.state_t = 0.0;
                        }
                        if e.burst > 0 {
                            e.state_t -= dt;
                            if e.state_t <= 0.0 {
                                e.state_t = 0.18;
                                e.burst -= 1;
                                e.muzzle = 0.08;
                                let ox = e.x + e.angle.cos() * 14.0;
                                let oy = e.y - 13.0 + e.angle.sin() * 14.0;
                                let (vx, vy) = aim_vec(ox, oy, tx, ty - 18.0, 240.0);
                                self.spawn_ebullet(ox, oy, vx, vy, 8.0, EBKind::Bullet, 0xFF7A1A, 3.0);
                                audio.sfx("shoot");
                            }
                        }
                    }
                }
                EnemyKind::Mutant => {
                    e.leap_cd -= dt;
                    if let Some((pi, tx, ty)) = target {
                        let dx = tx - e.x;
                        let adx = dx.abs();
                        e.facing = if dx >= 0.0 { 1 } else { -1 };
                        if e.state == EST_LEAP {
                            if e.contact_cd <= 0.0 && adx < 20.0 && (ty - e.y).abs() < 38.0 {
                                self.hurt_player(pi, 15.0, e.x, audio);
                                e.contact_cd = 0.6;
                            }
                            if e.on_ground {
                                e.state = EST_WALK;
                            }
                        } else {
                            e.vx = if adx > 30.0 { e.facing as f32 * def.speed } else { 0.0 };
                            if e.on_ground && e.leap_cd <= 0.0 && adx < 250.0 && adx > 40.0 {
                                e.vy = -430.0;
                                e.vx = clampf(dx / 0.75, -260.0, 260.0);
                                e.on_ground = false;
                                e.state = EST_LEAP;
                                e.leap_cd = 1.6;
                            }
                            if e.contact_cd <= 0.0 && adx < 24.0 && (ty - e.y).abs() < 38.0 {
                                self.hurt_player(pi, 12.0, e.x, audio);
                                e.contact_cd = 0.7;
                            }
                        }
                    }
                }
                EnemyKind::Biker => {
                    e.facing = -1;
                    e.vx = -def.speed;
                    for pi in 0..self.players.len() {
                        let (px, py, dead, out) = {
                            let p = &self.players[pi];
                            (p.x, p.y, p.dead, p.out)
                        };
                        if !dead && !out && (px - e.x).abs() < 28.0 && (py - e.y).abs() < 42.0 && e.contact_cd <= 0.0 {
                            self.hurt_player(pi, 16.0, e.x, audio);
                            e.contact_cd = 0.8;
                        }
                    }
                    if e.x < self.cam_x - 90.0 {
                        e.removed = true;
                    }
                }
                EnemyKind::Kamikaze => {
                    if let Some((_pi, tx, ty)) = target {
                        let dx = tx - e.x;
                        let adx = dx.abs();
                        e.facing = if dx >= 0.0 { 1 } else { -1 };
                        if e.state == EST_WINDUP {
                            e.vx = 0.0;
                            e.state_t -= dt;
                            if e.state_t <= 0.0 {
                                self.explode_eb(e.x, e.y - 14.0, 44.0, 18.0, audio);
                                self_destruct = true;
                                e.dead = true;
                                e.state = EST_DEAD;
                                e.dead_t = 0.0;
                            }
                        } else {
                            e.vx = e.facing as f32 * def.speed;
                            if adx < 34.0 && (ty - e.y).abs() < 42.0 {
                                e.state = EST_WINDUP;
                                e.state_t = 0.5;
                                e.vx = 0.0;
                                audio.sfx("boss_warn");
                            }
                        }
                    }
                }
            }

            // physics for grounded enemies
            if !def.flying && !e.anchored && !e.dead {
                if e.on_ground && e.vx != 0.0 && e.kind != EnemyKind::Biker && e.kind != EnemyKind::Mutant {
                    if self.level.ground_y_at(e.x + e.vx.signum() * 14.0).is_none() {
                        e.vx = 0.0;
                    }
                }
                e.vy += self.level.gravity * dt;
                if e.vy > 900.0 {
                    e.vy = 900.0;
                }
                e.x += e.vx * dt;
                e.y += e.vy * dt;
                if let Some(gy) = self.level.ground_y_at(e.x) {
                    if e.y >= gy && e.vy >= 0.0 {
                        e.y = gy;
                        e.vy = 0.0;
                        e.on_ground = true;
                    }
                } else {
                    e.on_ground = false;
                }
                if e.y > 300.0 {
                    e.removed = true;
                }
            }
            if e.kind == EnemyKind::Biker && !e.dead {
                e.x += e.vx * dt;
                e.y = GY;
            }

            self.enemies[i] = e;
            if self_destruct {
                self.on_enemy_killed(i, audio);
            }
        }
    }

    pub fn on_enemy_killed(&mut self, ei: usize, audio: &AudioEngine) {
        if ei >= self.enemies.len() {
            return;
        }
        let e = self.enemies[ei].clone();
        let def = *enemy_def(e.kind);
        self.score += def.score;
        self.level_kills += 1;
        self.run_kills += 1;
        self.float_text(e.x, e.y - def.h - 4.0, &format!("+{}", def.score), 0xFFD23F);
        for k in 0..8 {
            let a = k as f32 * 0.785 + self.rng.next();
            self.particles.push(Particle { x: e.x, y: e.y - def.h * 0.5, vx: a.cos() * 120.0, vy: a.sin() * 120.0 - 40.0, life: 0.4, max_life: 0.4, size: 3.0, color: if k % 2 == 0 { 0xFF7A1A } else { 0xFFD23F }, grav: 300.0 });
        }
        audio.sfx("enemy_die");
        self.unlock_achievement("first_blood", audio);
        // small chance of a health drop
        if self.rng.chance(0.07) {
            self.spawn_pickup(e.x, e.y - 12.0, Drop::Health);
        }
    }

    /// Returns true if the hit was applied (not blocked by a shield).
    pub fn damage_enemy_at(&mut self, ei: usize, dmg: f32, from_x: f32, pierce: bool, explosive: bool, _flame: bool, audio: &AudioEngine) -> bool {
        if ei >= self.enemies.len() {
            return false;
        }
        {
            let e = &self.enemies[ei];
            if e.dead {
                return false;
            }
            if e.kind == EnemyKind::Brute && e.shield_up && !pierce && !explosive {
                let dir_from = sign(from_x - e.x);
                if dir_from == e.facing as f32 || dir_from == 0.0 {
                    let (ex, ey) = (e.x, e.y - 22.0);
                    self.spawn_spark(ex + e.facing as f32 * 12.0, ey, 0xCFD8FF);
                    audio.sfx("hit");
                    return false;
                }
            }
        }
        let mut died = false;
        {
            let e = &mut self.enemies[ei];
            e.hp -= dmg;
            e.flash = 0.08;
            if e.hp <= 0.0 {
                e.hp = 0.0;
                e.dead = true;
                e.state = EST_DEAD;
                e.dead_t = 0.0;
                died = true;
            }
        }
        if died {
            if self.enemies[ei].kind == EnemyKind::Kamikaze {
                let (x, y) = (self.enemies[ei].x, self.enemies[ei].y - 14.0);
                self.explode_eb(x, y, 40.0, 16.0, audio);
            }
            self.on_enemy_killed(ei, audio);
        } else {
            audio.sfx("hit");
        }
        true
    }

    // ============================================================ EXPLOSIONS
    /// Enemy explosion: hurts players only.
    pub fn explode_eb(&mut self, x: f32, y: f32, radius: f32, dmg: f32, audio: &AudioEngine) {
        self.spawn_explosion_fx(x, y, radius, radius > 40.0);
        self.shake = self.shake.max(7.0);
        audio.sfx("explosion");
        for pi in 0..self.players.len() {
            let (px, py, dead, out) = {
                let p = &self.players[pi];
                (p.x, p.y - 16.0, p.dead, p.out)
            };
            if !dead && !out && dist(x, y, px, py) < radius + 6.0 {
                self.hurt_player(pi, dmg, x, audio);
            }
        }
    }

    /// Player explosion: hurts enemies, boss and crates.
    pub fn explode_player(&mut self, x: f32, y: f32, radius: f32, dmg: f32, audio: &AudioEngine) {
        self.spawn_explosion_fx(x, y, radius, radius > 40.0);
        self.shake = self.shake.max(8.0);
        audio.sfx("explosion");
        for ei in 0..self.enemies.len() {
            let (ex, ey, ew, dead) = {
                let e = &self.enemies[ei];
                (e.x, e.y - enemy_def(e.kind).h * 0.5, enemy_def(e.kind).w * 0.5, e.dead)
            };
            if !dead && dist(x, y, ex, ey) < radius + ew {
                self.damage_enemy_at(ei, dmg, x, true, true, false, audio);
            }
        }
        let boss_hit = match &self.boss {
            Some(b) => !b.dead && dist(x, y, b.x, b.y - b.h * 0.5) < radius + b.w * 0.5,
            None => false,
        };
        if boss_hit {
            self.damage_boss(dmg, x, false, audio);
        }
        for ci in 0..self.crates.len() {
            let (cx, cy, alive) = {
                let c = &self.crates[ci];
                (c.x, c.y - 9.0, c.alive)
            };
            if alive && dist(x, y, cx, cy) < radius + 4.0 {
                self.break_crate(ci, audio);
            }
        }
        for bi in 0..self.barrels.len() {
            let (bx, by, alive) = {
                let b = &self.barrels[bi];
                (b.x, b.y - 10.0, b.alive)
            };
            if alive && dist(x, y, bx, by) < radius + 6.0 {
                self.explode_barrel(bi, audio);
            }
        }
    }

    /// Red barrel: explodes, hurts players nearby, damages enemies/boss/crates and chains to nearby barrels.
    pub fn explode_barrel(&mut self, bi: usize, audio: &AudioEngine) {
        if bi >= self.barrels.len() || !self.barrels[bi].alive {
            return;
        }
        let (bx, by) = (self.barrels[bi].x, self.barrels[bi].y);
        self.barrels[bi].alive = false;
        self.score += 25;
        self.float_text(bx, by - 26.0, "+25", 0xFFD23F);
        self.explode_player(bx, by - 10.0, 46.0, 34.0, audio);
        self.explode_eb(bx, by - 10.0, 42.0, 12.0, audio);
    }

    pub fn damage_boss(&mut self, dmg: f32, from_x: f32, flame: bool, audio: &AudioEngine) {
        let (bx, by, bw, bh, died, blocked) = {
            let b = match self.boss.as_mut() {
                Some(b) => b,
                None => return,
            };
            if b.dead {
                return;
            }
            if b.invuln > 0.0 {
                return;
            }
            b.hp -= dmg;
            b.flash = 0.1;
            let mut died = false;
            if b.hp <= 0.0 {
                b.hp = 0.0;
                b.dead = true;
                b.dead_t = 0.0;
                died = true;
            }
            (b.x, b.y - b.h * 0.5, b.w, b.h, died, false)
        };
        let _ = (from_x, flame, blocked);
        if died {
            self.score += 5000;
            self.level_kills += 1;
            self.run_kills += 1;
            audio.sfx("boss_die");
            self.shake = 16.0;
            self.spawn_explosion_fx(bx, by, 60.0, true);
            for k in 0..5 {
                let ox = (k as f32 - 2.0) * bw * 0.28;
                self.spawn_explosion_fx(bx + ox, by + (k as f32 * 1.7).sin() * bh * 0.3, 40.0, true);
            }
            self.float_text(bx, by - bh * 0.5 - 8.0, "+5000", 0xFFD23F);
            self.unlock_achievement("boss_slayer", audio);
        } else {
            audio.sfx("boss_hit");
        }
    }

    // ============================================================ BULLETS
    fn update_bullets(&mut self, dt: f32, audio: &AudioEngine) {
        let mut i = 0;
        while i < self.bullets.len() {
            let mut b = self.bullets[i].clone();
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.life -= dt;
            let mut remove = b.life <= 0.0 || b.x < self.cam_x - 30.0 || b.x > self.cam_x + VIEW_W + 30.0 || b.y < -24.0 || b.y > 300.0;

            // world collision
            if !remove {
                let hit_ground = b.y >= GY && self.level.ground_y_at(b.x).is_some();
                let mut hit_solid = hit_ground;
                if !hit_solid {
                    for plat in &self.platforms {
                        if matches!(plat.kind, PlatKind::Solid) && b.x >= plat.x && b.x <= plat.x + plat.w && b.y >= plat.y && b.y <= plat.y + plat.h + 6.0 {
                            hit_solid = true;
                            break;
                        }
                    }
                }
                if hit_solid {
                    if b.explosive {
                        self.explode_player(b.x, b.y - 2.0, b.radius, b.dmg, audio);
                        remove = true;
                    } else if b.bounce > 0 && hit_ground && b.vy > 0.0 {
                        b.y = GY - 1.0;
                        b.vy = -b.vy.abs();
                        b.bounce -= 1;
                        self.spawn_spark(b.x, b.y, b.color);
                    } else {
                        self.spawn_spark(b.x, b.y, b.color);
                        remove = true;
                    }
                }
            }

            // crates
            if !remove {
                for ci in 0..self.crates.len() {
                    let (cx, cy, alive) = {
                        let c = &self.crates[ci];
                        (c.x, c.y, c.alive)
                    };
                    if alive && (b.x - cx).abs() < 12.0 && b.y > cy - 20.0 && b.y < cy + 2.0 {
                        if b.explosive {
                            self.explode_player(b.x, b.y, b.radius, b.dmg, audio);
                            remove = true;
                        } else {
                            self.break_crate(ci, audio);
                            if !b.pierce {
                                remove = true;
                            }
                        }
                        break;
                    }
                }
            }

            // explosive barrels
            if !remove {
                for bi in 0..self.barrels.len() {
                    let (bx, by, alive) = {
                        let b = &self.barrels[bi];
                        (b.x, b.y, b.alive)
                    };
                    if alive && (b.x - bx).abs() < 11.0 && b.y > by - 22.0 && b.y < by + 2.0 {
                        self.explode_barrel(bi, audio);
                        if !b.pierce {
                            remove = true;
                        }
                        break;
                    }
                }
            }

            // enemies
            if !remove {
                let mut hit_idx: Option<usize> = None;
                for (ei, e) in self.enemies.iter().enumerate() {
                    if e.dead {
                        continue;
                    }
                    if b.hit.contains(&e.uid) {
                        continue;
                    }
                    let ed = enemy_def(e.kind);
                    let hw = ed.w * 0.5 + b.size + 1.0;
                    let top = e.y - ed.h;
                    if (b.x - e.x).abs() < hw && b.y > top - 2.0 && b.y < e.y + 2.0 {
                        hit_idx = Some(ei);
                        break;
                    }
                }
                if let Some(ei) = hit_idx {
                    if b.explosive {
                        self.explode_player(b.x, b.y, b.radius, b.dmg, audio);
                        remove = true;
                    } else {
                        let uid = self.enemies[ei].uid;
                        self.damage_enemy_at(ei, b.dmg, b.x, b.pierce, false, b.flame, audio);
                        if b.pierce {
                            b.hit.push(uid);
                        } else {
                            remove = true;
                        }
                    }
                }
            }

            // boss
            if !remove {
                let hit_boss = match &self.boss {
                    Some(bs) => !bs.dead && (b.x - bs.x).abs() < bs.w * 0.5 + b.size && b.y > bs.y - bs.h && b.y < bs.y + 2.0,
                    None => false,
                };
                if hit_boss {
                    if b.explosive {
                        self.explode_player(b.x, b.y, b.radius, b.dmg, audio);
                        remove = true;
                    } else {
                        let mut d = b.dmg;
                        if b.owner_char == CharId::Nvidia {
                            d *= char_def(CharId::Nvidia).boss_dmg_mult;
                        }
                        self.damage_boss(d, b.x, b.flame, audio);
                        if !b.pierce {
                            remove = true;
                        }
                    }
                }
            }

            if remove {
                self.bullets.remove(i);
            } else {
                self.bullets[i] = b;
                i += 1;
            }
        }
    }

    fn update_ebullets(&mut self, dt: f32, audio: &AudioEngine) {
        let mut i = 0;
        while i < self.ebullets.len() {
            let mut b = self.ebullets[i].clone();
            let mut remove = false;
            match b.kind {
                EBKind::Bullet | EBKind::Orb => {
                    b.x += b.vx * dt;
                    b.y += b.vy * dt;
                    b.life -= dt;
                    if b.life <= 0.0 || b.x < self.cam_x - 40.0 || b.x > self.cam_x + VIEW_W + 40.0 || b.y < -30.0 || b.y > 300.0 {
                        remove = true;
                    }
                    if !remove && b.y >= GY && self.level.ground_y_at(b.x).is_some() {
                        remove = true;
                        self.spawn_spark(b.x, b.y, b.color);
                    }
                    if !remove {
                        for plat in &self.platforms {
                            if matches!(plat.kind, PlatKind::Solid) && b.x >= plat.x && b.x <= plat.x + plat.w && b.y >= plat.y && b.y <= plat.y + plat.h + 6.0 {
                                remove = true;
                                break;
                            }
                        }
                    }
                    // enemy fire also detonates red barrels (they used to pass straight through)
                    if !remove {
                        for bi in 0..self.barrels.len() {
                            let (bx, by, alive) = {
                                let bar = &self.barrels[bi];
                                (bar.x, bar.y, bar.alive)
                            };
                            if alive && (b.x - bx).abs() < 11.0 && b.y > by - 22.0 && b.y < by + 2.0 {
                                self.explode_barrel(bi, audio);
                                remove = true;
                                break;
                            }
                        }
                    }
                }
                EBKind::Grenade => {
                    b.vy += b.gravity * dt;
                    b.x += b.vx * dt;
                    b.y += b.vy * dt;
                    b.fuse -= dt;
                    if b.y >= GY && self.level.ground_y_at(b.x).is_some() {
                        b.y = GY - 2.0;
                        b.vy = -b.vy.abs() * 0.35;
                        b.vx *= 0.6;
                        if b.vy.abs() < 40.0 {
                            b.vy = 0.0;
                        }
                    }
                    if b.fuse <= 0.0 {
                        self.explode_eb(b.x, b.y, b.radius, b.dmg, audio);
                        remove = true;
                    }
                }
                EBKind::Wave => {
                    b.x += b.vx * dt;
                    b.life -= dt;
                    b.y = GY - 7.0;
                    if b.life <= 0.0 || b.x < self.cam_x - 30.0 || b.x > self.cam_x + VIEW_W + 30.0 {
                        remove = true;
                    }
                }
                EBKind::Mine => {
                    b.life -= dt;
                    b.fuse -= dt;
                    b.y = GY - 4.0;
                    if b.fuse <= 0.0 {
                        self.explode_eb(b.x, b.y, b.radius, b.dmg, audio);
                        remove = true;
                    } else {
                        let mut boom = false;
                        for p in &self.players {
                            if !p.out && !p.dead && (p.x - b.x).abs() < 30.0 && (p.y - b.y).abs() < 40.0 {
                                boom = true;
                            }
                        }
                        if boom && b.life < 3.8 {
                            self.explode_eb(b.x, b.y, b.radius, b.dmg, audio);
                            remove = true;
                        }
                    }
                }
                EBKind::Saw => {
                    b.x += b.vx * dt;
                    b.life -= dt;
                    b.y = GY - 10.0;
                    let ax = self.level.arena_x();
                    if b.x < ax + 12.0 {
                        b.x = ax + 12.0;
                        b.vx = b.vx.abs();
                    }
                    if b.x > self.level.width - 12.0 {
                        b.x = self.level.width - 12.0;
                        b.vx = -b.vx.abs();
                    }
                    if b.life <= 0.0 {
                        remove = true;
                    }
                }
                EBKind::Icicle => {
                    b.vy += b.gravity * dt;
                    b.y += b.vy * dt;
                    b.life -= dt;
                    if b.y >= GY && self.level.ground_y_at(b.x).is_some() {
                        self.explode_eb(b.x, GY - 6.0, 22.0, b.dmg, audio);
                        remove = true;
                    }
                    if b.life <= 0.0 {
                        remove = true;
                    }
                }
                EBKind::Acid => {
                    b.vy += b.gravity * dt;
                    b.x += b.vx * dt;
                    b.y += b.vy * dt;
                    b.life -= dt;
                    if b.y >= GY && self.level.ground_y_at(b.x).is_some() {
                        self.puddles.push(Puddle { x: b.x, y: GY, w: 38.0, t: 3.0, tick: 0.0 });
                        remove = true;
                    }
                    if b.life <= 0.0 {
                        remove = true;
                    }
                }
            }

            // hit players
            if !remove && b.kind != EBKind::Mine {
                for pi in 0..self.players.len() {
                    let (px, py, ph, dead, out) = {
                        let p = &self.players[pi];
                        (p.x, p.y, p.height(), p.dead, p.out)
                    };
                    if dead || out {
                        continue;
                    }
                    let hit = match b.kind {
                        EBKind::Wave => (px - b.x).abs() < 16.0 && py > GY - 22.0,
                        EBKind::Grenade => (px - b.x).abs() < 8.0 && b.y > py - ph && b.y < py + 4.0,
                        EBKind::Saw => (px - b.x).abs() < 8.0 + 10.0 && (py - 16.0 - b.y).abs() < 22.0,
                        EBKind::Icicle => (px - b.x).abs() < 6.0 + b.radius && b.y > py - ph - b.radius && b.y < py + b.radius,
                        EBKind::Acid => (px - b.x).abs() < 6.0 + b.radius && b.y > py - ph && b.y < py + 4.0,
                        _ => (px - b.x).abs() < 7.0 + b.radius && b.y > py - ph - b.radius && b.y < py + b.radius,
                    };
                    if hit {
                        match b.kind {
                            EBKind::Grenade => {
                                self.explode_eb(b.x, b.y, b.radius, b.dmg, audio);
                                remove = true;
                            }
                            EBKind::Acid => {
                                self.hurt_player(pi, b.dmg, b.x, audio);
                                remove = true;
                            }
                            EBKind::Saw => {
                                self.hurt_player(pi, b.dmg, b.x, audio);
                            }
                            _ => {
                                self.hurt_player(pi, b.dmg, b.x, audio);
                                if b.kind == EBKind::Bullet || b.kind == EBKind::Orb || b.kind == EBKind::Icicle {
                                    remove = true;
                                }
                            }
                        }
                        if remove {
                            break;
                        }
                    }
                }
            }

            if remove {
                self.ebullets.remove(i);
            } else {
                self.ebullets[i] = b;
                i += 1;
            }
        }
    }

    // ============================================================ BEAMS / MARKERS / PUDDLES / STATIC HAZARDS
    fn update_beams(&mut self, dt: f32, audio: &AudioEngine) {
        for b in self.beams.iter_mut() {
            b.t += dt;
        }
        let mut active_hits: Vec<f32> = Vec::new();
        for b in &self.beams {
            if b.t >= b.telegraph && b.t < b.telegraph + b.active {
                active_hits.push(b.x);
                active_hits.push(b.y);
                active_hits.push(b.w);
                active_hits.push(b.h);
                active_hits.push(b.dmg);
            }
        }
        let mut k = 0;
        while k + 4 < active_hits.len() {
            let (x, y, w, h, dmg) = (active_hits[k], active_hits[k + 1], active_hits[k + 2], active_hits[k + 3], active_hits[k + 4]);
            for pi in 0..self.players.len() {
                let (px, py, ph, dead, out) = {
                    let p = &self.players[pi];
                    (p.x, p.y, p.height(), p.dead, p.out)
                };
                if !dead && !out && overlap(px - 6.0, py - ph, 12.0, ph, x, y, w, h) {
                    self.hurt_player(pi, dmg, x + w * 0.5, audio);
                }
            }
            k += 5;
        }
        self.beams.retain(|b| b.t < b.telegraph + b.active + 0.1);
    }

    fn update_markers(&mut self, dt: f32, audio: &AudioEngine) {
        let mut i = 0;
        while i < self.markers.len() {
            let mut m = self.markers[i];
            m.t += dt;
            if m.t >= m.delay {
                if m.kind == 0 {
                    self.explode_eb(m.x, m.y, m.radius, m.dmg, audio);
                } else {
                    let mut eb = EBullet::new(m.x, m.y, 0.0, 120.0, m.dmg, EBKind::Icicle, 0x9AD0FF, 5.0);
                    eb.gravity = 700.0;
                    eb.life = 3.0;
                    self.ebullets.push(eb);
                }
                self.markers.remove(i);
            } else {
                self.markers[i] = m;
                i += 1;
            }
        }
    }

    fn update_puddles(&mut self, dt: f32, audio: &AudioEngine) {
        let mut i = 0;
        while i < self.puddles.len() {
            let mut p = self.puddles[i];
            p.t -= dt;
            p.tick -= dt;
            if p.tick <= 0.0 {
                let mut hit = false;
                for pi in 0..self.players.len() {
                    let (px, py, dead, out) = {
                        let pl = &self.players[pi];
                        (pl.x, pl.y, pl.dead, pl.out)
                    };
                    if !dead && !out && (px - p.x).abs() < p.w * 0.5 + 4.0 && py > GY - 8.0 {
                        self.hurt_player(pi, 8.0, p.x, audio);
                        hit = true;
                    }
                }
                if hit {
                    p.tick = 0.6;
                }
            }
            if p.t <= 0.0 {
                self.puddles.remove(i);
            } else {
                self.puddles[i] = p;
                i += 1;
            }
        }
    }

    fn update_static_hazards(&mut self, dt: f32, audio: &AudioEngine) {
        let t = self.time;
        for hi in 0..self.level.hazards.len() {
            let hz = self.level.hazards[hi];
            match hz.kind {
                HazardKind::Spike => {
                    for pi in 0..self.players.len() {
                        let (px, py, dead, out) = {
                            let p = &self.players[pi];
                            (p.x, p.y, p.dead, p.out)
                        };
                        if !dead && !out && px + 6.0 > hz.x && px - 6.0 < hz.x + hz.w && py > hz.y - 6.0 {
                            self.hurt_player(pi, 15.0, hz.x + hz.w * 0.5, audio);
                        }
                    }
                }
                HazardKind::Laser(phase) => {
                    let on = (t * 4.0 + phase).sin() > -0.2;
                    if on {
                        for pi in 0..self.players.len() {
                            let (px, py, ph, dead, out) = {
                                let p = &self.players[pi];
                                (p.x, p.y, p.height(), p.dead, p.out)
                            };
                            if !dead && !out && overlap(px - 6.0, py - ph, 12.0, ph, hz.x - 2.0, hz.y, hz.w + 4.0, hz.h) {
                                self.hurt_player(pi, 12.0, hz.x + hz.w * 0.5, audio);
                            }
                        }
                    }
                }
                HazardKind::Acid => {
                    for pi in 0..self.players.len() {
                        let (px, py, dead, out) = {
                            let p = &self.players[pi];
                            (p.x, p.y, p.dead, p.out)
                        };
                        if !dead && !out && px + 6.0 > hz.x && px - 6.0 < hz.x + hz.w && py > GY - 6.0 {
                            self.hurt_player(pi, 8.0, hz.x + hz.w * 0.5, audio);
                        }
                    }
                }
            }
        }
        let _ = dt;
    }

    fn check_checkpoints(&mut self, audio: &AudioEngine) {
        for i in 0..self.checkpoints.len() {
            if self.checkpoints[i].active {
                continue;
            }
            let cx = self.checkpoints[i].x;
            let mut trigger = false;
            for p in &self.players {
                if !p.out && !p.dead && p.x >= cx {
                    trigger = true;
                }
            }
            if trigger {
                self.checkpoints[i].active = true;
                if cx > self.respawn_x {
                    self.respawn_x = cx;
                }
                self.score += 100;
                self.toast("CHECKPOINT", 0xFF3D8B);
                audio.sfx("checkpoint");
            }
        }
    }

    fn check_tag(&mut self, audio: &AudioEngine) {
        if self.tag.taken {
            return;
        }
        let (tx, ty) = (self.tag.x, self.tag.y);
        for p in &self.players {
            if p.out || p.dead {
                continue;
            }
            let h = p.height();
            if overlap(p.x - 7.0, p.y - h, 14.0, h, tx - 4.0, ty - 4.0, 44.0, 16.0) {
                self.tag.taken = true;
                self.score += 500;
                self.level_tags += 1;
                self.float_text(tx + 18.0, ty - 4.0, "+500 MARCA GENTLE", 0x2DE2E6);
                self.toast("MARCA GENTLE DE LA RESISTENCIA ENCONTRADA", 0x2DE2E6);
                audio.sfx("tag");
                if self.level_index < 10 && !self.save.tags[self.level_index] {
                    self.save.tags[self.level_index] = true;
                    self.save.save();
                }
                if self.save.tags.iter().all(|t| *t) {
                    self.unlock_achievement("tag_hunter", audio);
                }
                break;
            }
        }
    }

    // ============================================================ BOSS START (logic in bosses.rs)
    pub fn start_boss(&mut self, audio: &mut AudioEngine) {
        self.boss_active = true;
        self.boss_intro = 2.4;
        self.cam_x = self.level.arena_x();
        let nb = self.create_boss(self.level.boss);
        self.boss = Some(nb);
        audio.sfx("boss_warn");
        // Sniper boss needs perches inside the arena
        if self.level.boss == BossKind::Sniper {
            let ax = self.level.arena_x();
            for px in [40.0f32, 195.0, 350.0] {
                self.platforms.push(PlatformRt { base_x: ax + px, base_y: 140.0, x: ax + px, y: 140.0, w: 90.0, h: 8.0, kind: PlatKind::OneWay, dx: 0.0, dy: 0.0 });
            }
        }
        // clear leftover enemy bullets so the boss starts clean
        self.ebullets.clear();
        self.beams.clear();
        self.markers.clear();
    }

    // ============================================================ LEVEL CLEAR / GAME OVER
    fn level_clear(&mut self, audio: &mut AudioEngine) {
        self.boss = None;
        self.ebullets.clear();
        self.beams.clear();
        self.markers.clear();
        let alive_lives: i32 = self.players.iter().map(|p| p.lives.max(0)).sum();
        let no_death = self.level_deaths == 0;
        let bonus = 1000 + alive_lives * 100 + if no_death { 1000 } else { 0 } + self.level_tags * 250;
        self.level_bonus = bonus;
        self.score += bonus;
        self.save.unlocked = self.save.unlocked.max((self.level_index + 1).min(9));
        self.save.save();
        if self.level_index == 0 {
            self.unlock_achievement("cleaner", audio);
        }
        if !self.level_took_damage {
            self.unlock_achievement("untouchable", audio);
        }
        if self.run_coop {
            self.unlock_achievement("coop", audio);
        }
        // Arsenal MW2: all 5 weapon categories used during this run
        let used_any_multi = self.level_weapons_used[weapon_index(WeaponKind::Famas)] || self.level_weapons_used[weapon_index(WeaponKind::Striker)];
        let arsenal = self.level_weapons_used[weapon_index(WeaponKind::Scar)]
            && used_any_multi
            && self.level_weapons_used[weapon_index(WeaponKind::Intervention)]
            && self.level_weapons_used[weapon_index(WeaponKind::Flamethrower)]
            && self.level_weapons_used[weapon_index(WeaponKind::Rpg)];
        if arsenal {
            self.unlock_achievement("arsenal", audio);
        }
        self.total_kills += self.level_kills;
        audio.sfx("win");
        if self.level_index >= 9 {
            self.unlock_achievement("kingpin", audio);
            self.save.save();
            self.screen = Screen::Victory;
            self.focus = 0;
            self.score_saved = false;
        } else {
            self.screen = Screen::LevelClear;
            self.focus = 0;
            self.score_saved = false;
            self.clear_t = 0.0;
        }
    }

    fn game_over(&mut self, audio: &mut AudioEngine) {
        audio.sfx("lose");
        self.screen = Screen::GameOver;
        self.focus = 0;
        self.score_saved = false;
        self.rank_pos = 0;
    }

    // ============================================================ PAUSE / QUIT
    pub fn restart_level(&mut self, audio: &mut AudioEngine) {
        self.score = self.level_start_score;
        self.level_weapons_used = [false; 15];
        self.start_level(self.level_index, audio, false);
    }

    pub fn quit_to_title(&mut self, audio: &mut AudioEngine) {
        self.screen = Screen::Title;
        self.focus = 0;
        self.boss = None;
        self.boss_active = false;
        audio.sfx("menu");
    }
}

pub fn aim_vec(fx: f32, fy: f32, tx: f32, ty: f32, speed: f32) -> (f32, f32) {
    let dx = tx - fx;
    let dy = ty - fy;
    let l = (dx * dx + dy * dy).sqrt().max(0.001);
    (dx / l * speed, dy / l * speed)
}

pub fn move_towards(v: f32, target: f32, max_delta: f32) -> f32 {
    if (target - v).abs() <= max_delta {
        target
    } else {
        v + (target - v).signum() * max_delta
    }
}
