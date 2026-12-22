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
