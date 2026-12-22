// AI-generated key art (Nano Banana 3 via Gemini web), downscaled to crisp 16-bit PNGs and embedded.
#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::HashMap;

use macroquad::prelude::*;

use crate::data::ThemeId;

thread_local! {
    static CACHE: RefCell<HashMap<&'static str, Texture2D>> = RefCell::new(HashMap::new());
}

fn cached(key: &'static str, bytes: &'static [u8]) -> Option<Texture2D> {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(t) = c.get(key) {
            return Some(t.clone());
        }
        let t = Texture2D::from_file_with_format(bytes, None);
        t.set_filter(FilterMode::Nearest);
        c.insert(key, t.clone());
        Some(t)
    })
}

pub fn title() -> Option<Texture2D> {
    cached("title", include_bytes!("../art/title.png"))
}

pub fn bg(theme: ThemeId) -> Option<Texture2D> {
    let (key, bytes): (&'static str, &'static [u8]) = match theme {
        ThemeId::Bronx => ("bg_bronx", include_bytes!("../art/bg_bronx.png")),
        ThemeId::Rooftops => ("bg_rooftops", include_bytes!("../art/bg_rooftops.png")),
        ThemeId::Subway => ("bg_subway", include_bytes!("../art/bg_subway.png")),
        ThemeId::Precinct => ("bg_precinct", include_bytes!("../art/bg_precinct.png")),
        ThemeId::Bridge => ("bg_bridge", include_bytes!("../art/bg_bridge.png")),
        ThemeId::Winter => ("bg_winter", include_bytes!("../art/bg_winter.png")),
        ThemeId::Warehouse => ("bg_warehouse", include_bytes!("../art/bg_warehouse.png")),
        ThemeId::Lab => ("bg_lab", include_bytes!("../art/bg_lab.png")),
        ThemeId::Tower => ("bg_tower", include_bytes!("../art/bg_tower.png")),
        ThemeId::Fortress => ("bg_fortress", include_bytes!("../art/bg_fortress.png")),
    };
    cached(key, bytes)
}

pub fn portrait(char_idx: usize) -> Option<Texture2D> {
    let (key, bytes): (&'static str, &'static [u8]) = match char_idx {
        0 => ("port_google", include_bytes!("../art/port_google.png")),
        1 => ("port_apple", include_bytes!("../art/port_apple.png")),
        2 => ("port_nvidia", include_bytes!("../art/port_nvidia.png")),
        _ => ("port_gentleman", include_bytes!("../art/port_gentleman.png")),
    };
    cached(key, bytes)
}

pub fn sprite(char_idx: usize) -> Option<Texture2D> {
    let (key, bytes): (&'static str, &'static [u8]) = match char_idx {
        0 => ("spr_google", include_bytes!("../art/spr_google.png")),
        1 => ("spr_apple", include_bytes!("../art/spr_apple.png")),
        2 => ("spr_nvidia", include_bytes!("../art/spr_nvidia.png")),
        _ => ("spr_gentleman", include_bytes!("../art/spr_gentleman.png")),
    };
    cached(key, bytes)
}

/// Aim-up pose: same hero facing RIGHT with the weapon raised pointing UP.
pub fn sprite_up(char_idx: usize) -> Option<Texture2D> {
    let (key, bytes): (&'static str, &'static [u8]) = match char_idx {
        0 => ("spr_google_up", include_bytes!("../art/spr_google_up.png")),
        1 => ("spr_apple_up", include_bytes!("../art/spr_apple_up.png")),
        2 => ("spr_nvidia_up", include_bytes!("../art/spr_nvidia_up.png")),
        _ => ("spr_gentleman_up", include_bytes!("../art/spr_gentleman_up.png")),
    };
    cached(key, bytes)
}

pub fn sprite_up2(char_idx: usize) -> Option<Texture2D> {
    let (key, bytes): (&'static str, &'static [u8]) = match char_idx {
        0 => ("spr_google_up2", include_bytes!("../art/spr_google_up2.png")),
        1 => ("spr_apple_up2", include_bytes!("../art/spr_apple_up2.png")),
        2 => ("spr_nvidia_up2", include_bytes!("../art/spr_nvidia_up2.png")),
        _ => ("spr_gentleman_up2", include_bytes!("../art/spr_gentleman_up2.png")),
    };
    cached(key, bytes)
}

pub fn boss_splash(kind: crate::data::BossKind) -> Option<Texture2D> {
    use crate::data::BossKind::*;
    let (key, bytes): (&'static str, &'static [u8]) = match kind {
        Mook => ("boss_mook", include_bytes!("../art/boss_mook.png")),
        Sniper => ("boss_sniper", include_bytes!("../art/boss_sniper.png")),
        Train => ("boss_train", include_bytes!("../art/boss_train.png")),
        Mech => ("boss_mech", include_bytes!("../art/boss_mech.png")),
        Reaper => ("boss_reaper", include_bytes!("../art/boss_reaper.png")),
        Frost => ("boss_frost", include_bytes!("../art/boss_frost.png")),
        Crusher => ("boss_crusher", include_bytes!("../art/boss_crusher.png")),
        Mutant => ("boss_mutant", include_bytes!("../art/boss_mutant.png")),
        Warden => ("boss_warden", include_bytes!("../art/boss_warden.png")),
        Kingpin => ("boss_kingpin", include_bytes!("../art/boss_kingpin.png")),
    };
    cached(key, bytes)
}

/// Illustrated guide pages: 0 controls, 1 weapons, 2 powerups, 3 tips art.
pub fn help_art(n: usize) -> Option<Texture2D> {
    let (key, bytes): (&'static str, &'static [u8]) = match n {
        0 => ("help_controls", include_bytes!("../art/help_controls.png")),
        1 => ("help_weapons", include_bytes!("../art/help_weapons.png")),
        2 => ("help_powerups", include_bytes!("../art/help_powerups.png")),
        _ => ("help_tips", include_bytes!("../art/help_tips.png")),
    };
    cached(key, bytes)
}

pub fn story(n: usize) -> Option<Texture2D> {
    let (key, bytes): (&'static str, &'static [u8]) = match n {
        1 => ("story_1", include_bytes!("../art/story_1.png")),
        2 => ("story_2", include_bytes!("../art/story_2.png")),
        3 => ("story_3", include_bytes!("../art/story_3.png")),
        4 => ("story_4", include_bytes!("../art/story_4.png")),
        _ => ("story_5", include_bytes!("../art/story_5.png")),
    };
    cached(key, bytes)
}

pub fn boss_sprite(kind: crate::data::BossKind) -> Option<Texture2D> {
    use crate::data::BossKind::*;
    let (key, bytes): (&'static str, &'static [u8]) = match kind {
        Mook => ("bosspr_mook", include_bytes!("../art/bosspr_mook.png")),
        Sniper => ("bosspr_sniper", include_bytes!("../art/bosspr_sniper.png")),
        Train => ("bosspr_train", include_bytes!("../art/bosspr_train.png")),
        Mech => ("bosspr_mech", include_bytes!("../art/bosspr_mech.png")),
        Reaper => ("bosspr_reaper", include_bytes!("../art/bosspr_reaper.png")),
        Frost => ("bosspr_frost", include_bytes!("../art/bosspr_frost.png")),
        Crusher => ("bosspr_crusher", include_bytes!("../art/bosspr_crusher.png")),
        Mutant => ("bosspr_mutant", include_bytes!("../art/bosspr_mutant.png")),
        Warden => ("bosspr_warden", include_bytes!("../art/bosspr_warden.png")),
        Kingpin => ("bosspr_kingpin", include_bytes!("../art/bosspr_kingpin.png")),
    };
    cached(key, bytes)
}

pub fn hud_portrait(char_idx: usize) -> Option<Texture2D> {
    let (key, bytes): (&'static str, &'static [u8]) = match char_idx {
        0 => ("hud_google", include_bytes!("../art/hud_google.png")),
        1 => ("hud_apple", include_bytes!("../art/hud_apple.png")),
        2 => ("hud_nvidia", include_bytes!("../art/hud_nvidia.png")),
        _ => ("hud_gentleman", include_bytes!("../art/hud_gentleman.png")),
    };
    cached(key, bytes)
}

/// Strip of 15 equal cells (one per weapon, in WeaponKind/ALL_WEAPONS order:
/// SCAR-H, ACR, FAMAS, STRIKER, INTERVENTION, LANZALLAMAS, RPG-7, M4A1, UMP45,
/// AK-47, TAR-21, WA2000, BARRETT .50, AA-12, MINIMI).
pub fn weapon_icons() -> Option<Texture2D> {
    cached("wicons", include_bytes!("../art/wicons.png"))
}

/// Achievement icon sheet: 124x72, 4 columns x 3 rows of 31x24 cells
/// (icon i = row i/4, col i%4, in ACHIEVEMENTS order).
pub fn ach_icons() -> Option<Texture2D> {
    cached("ach_icons", include_bytes!("../art/ach_icons.png"))
}

/// Ranking screen banner art (512x288, shown cropped as a wide header banner).
pub fn ranking_bg() -> Option<Texture2D> {
    cached("ranking_bg", include_bytes!("../art/ranking_bg.png"))
}

/// Red explosive barrel (16x22; current placeholder file is 13x22 and gets
/// scaled to the 16x22 dest in draw_world).
pub fn barrel() -> Option<Texture2D> {
    cached("obj_barrel", include_bytes!("../art/obj_barrel.png"))
}

/// Pickup sheet: 5 cells in a row of 16x16 (0 medkit, 1 speed boots, 2 shield,
/// 3 life heart, 4 weapon crate).
pub fn pickup_sheet() -> Option<Texture2D> {
    cached("obj_pickups", include_bytes!("../art/obj_pickups.png"))
}

pub fn enemy_sprite(kind: crate::data::EnemyKind) -> Option<Texture2D> {
    use crate::data::EnemyKind::*;
    let (key, bytes): (&'static str, &'static [u8]) = match kind {
        Thug => ("enemy_thug", include_bytes!("../art/enemy_thug.png")),
        Gunner => ("enemy_gunner", include_bytes!("../art/enemy_gunner.png")),
        Sniper => ("enemy_sniper", include_bytes!("../art/enemy_sniper.png")),
        Drone => ("enemy_drone", include_bytes!("../art/enemy_drone.png")),
        Bomber => ("enemy_bomber", include_bytes!("../art/enemy_bomber.png")),
        Brute => ("enemy_brute", include_bytes!("../art/enemy_brute.png")),
        Turret => ("enemy_turret", include_bytes!("../art/enemy_turret.png")),
        Mutant => ("enemy_mutant", include_bytes!("../art/enemy_mutant.png")),
        Biker => ("enemy_biker", include_bytes!("../art/enemy_biker.png")),
        Kamikaze => ("enemy_kamikaze", include_bytes!("../art/enemy_kamikaze.png")),
    };
    cached(key, bytes)
}
