// Data-integrity unit tests: levels, weapons, characters, enemies, bosses, achievements, save data.
// These tests only touch in-memory data; SaveData::load()/save() are never called (filesystem/localStorage).

use crate::data::*;
use crate::game::SaveData;

fn levels() -> Vec<LevelDef> {
    build_levels()
}

// ============================================================ LEVELS

#[test]
fn levels_ten_indices_and_continuous_arena_ground() {
    let lv = levels();
    assert_eq!(lv.len(), 11, "expected 10 main levels + 1 secret level");
    for (i, l) in lv.iter().enumerate() {
        assert_eq!(l.index, i, "level at position {} has index {} (indices must be 0..=9)", i, l.index);
        assert!(l.width >= 3200.0, "level {} ({}) width {} < 3200", l.index, l.name, l.width);
        assert!(
            l.ground_y_at(l.arena_x()).is_some(),
            "level {} ({}) has no ground at arena_x {}",
            l.index, l.name, l.arena_x()
        );
        assert!(
            l.ground_y_at(l.width - 1.0).is_some(),
            "level {} ({}) has no ground at width - 1",
            l.index, l.name
        );
    }
}

#[test]
fn levels_boss_trigger_inside_width() {
    for l in levels() {
        assert!(
            l.boss_trigger_x() < l.width,
            "level {} ({}) boss_trigger_x {} >= width {}",
            l.index, l.name, l.boss_trigger_x(), l.width
        );
    }
}

#[test]
fn levels_spawn_x_within_bounds() {
    for l in levels() {
        for s in &l.spawns {
            assert!(
                s.x >= 0.0 && s.x <= l.width,
                "level {} spawn {} at x {} outside [0, {}]",
                l.index, s.kind as u8, s.x, l.width
            );
        }
    }
}

#[test]
fn levels_crates_on_ground_and_outside_ground_hazards() {
    for l in levels() {
        let ground_hazards: Vec<&HazardDef> = l
            .hazards
            .iter()
            .filter(|h| matches!(h.kind, HazardKind::Spike | HazardKind::Acid) && h.y + h.h >= GY)
            .collect();
        for c in &l.crates {
            assert!(
                l.ground_y_at(c.x).is_some(),
                "level {} crate at x {} is not over ground",
                l.index, c.x
            );
            for h in &ground_hazards {
                assert!(
                    !(c.x >= h.x && c.x <= h.x + h.w),
                    "level {} crate at x {} sits inside ground hazard rect [{}, {}]",
                    l.index, c.x, h.x, h.x + h.w
                );
            }
        }
    }
}

#[test]
fn levels_checkpoints_sorted_on_ground_within_arena() {
    for l in levels() {
        let mut prev = 0.0;
        for &c in &l.checkpoints {
            assert!(c > prev, "level {} checkpoints not strictly ascending at x {}", l.index, c);
            prev = c;
            assert!(c > 0.0 && c < l.arena_x(), "level {} checkpoint {} outside (0, arena_x {})", l.index, c, l.arena_x());
            assert!(l.ground_y_at(c).is_some(), "level {} checkpoint {} not on ground", l.index, c);
        }
    }
}

#[test]
fn levels_tag_position_valid() {
    for l in levels() {
        let (tx, ty) = l.tag;
        assert!(tx >= 0.0 && tx <= l.width, "level {} tag x {} outside [0, {}]", l.index, tx, l.width);
        assert!(ty < GY, "level {} tag y {} not above ground (GY = {})", l.index, ty, GY);
    }
}

#[test]
fn levels_boss_music_assigned() {
    for l in levels() {
        assert!(
            matches!(l.boss_music, MusicId::Boss | MusicId::BossFinal),
            "level {} ({}) has no boss music assigned ({:?})",
            l.index, l.name, l.boss_music
        );
    }
}

// ============================================================ WEAPONS

#[test]
fn weapons_fifteen_defs_and_required_categories() {
    assert_eq!(WEAPON_DEFS.len(), 15, "expected exactly 15 weapon defs");
    let has = |k: WeaponKind| WEAPON_DEFS.iter().any(|w| w.kind == k);

    // Conventional shot: Scar or Acr.
    assert!(has(WeaponKind::Scar) || has(WeaponKind::Acr), "no conventional weapon (SCAR or ACR)");
    // Multiple shot: Famas or Striker.
    assert!(has(WeaponKind::Famas) || has(WeaponKind::Striker), "no multiple-shot weapon (FAMAS or STRIKER)");
    // Laser: Intervention.
    assert!(has(WeaponKind::Intervention), "no laser weapon (INTERVENTION)");
    // Flamethrower.
    assert!(has(WeaponKind::Flamethrower), "no flamethrower");
    // Rocket launcher: RPG.
    assert!(has(WeaponKind::Rpg), "no rocket launcher (RPG)");
    // MW2-inspired additions.
    assert!(has(WeaponKind::M4), "no M4A1");
    assert!(has(WeaponKind::Ump), "no UMP45");
    assert!(has(WeaponKind::Ak), "no AK-47");
    assert!(has(WeaponKind::Tar), "no TAR-21");
    assert!(has(WeaponKind::Wa2000), "no WA2000");
    assert!(has(WeaponKind::Barrett), "no BARRETT .50");
    assert!(has(WeaponKind::Aa12), "no AA-12");
    assert!(has(WeaponKind::Minimi), "no MINIMI");

    for w in &WEAPON_DEFS {
        assert!(!w.cat.is_empty(), "weapon {} has empty category", w.name);
    }
}

#[test]
fn weapons_all_kinds_have_defs_in_strip_order_and_unique_names() {
    assert_eq!(ALL_WEAPONS.len(), WEAPON_DEFS.len(), "ALL_WEAPONS and WEAPON_DEFS must cover the same weapons");
    for (i, k) in ALL_WEAPONS.iter().enumerate() {
        assert_eq!(WEAPON_DEFS[i].kind, *k, "WEAPON_DEFS[{}] kind {:?} != ALL_WEAPONS[{}] {:?} (icon strip order)", i, WEAPON_DEFS[i].kind, i, k);
    }
    let mut names: Vec<&str> = WEAPON_DEFS.iter().map(|w| w.name).collect();
    let total = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), total, "weapon names must be unique, got {:?}", names);
}

#[test]
fn weapons_infinite_ammo_only_scar_and_positive_finite_ammo() {
    for w in &WEAPON_DEFS {
        if w.ammo == -1 {
            assert_eq!(w.kind, WeaponKind::Scar, "weapon {} has infinite ammo but is not the SCAR", w.name);
        } else {
            assert!(w.ammo > 0, "weapon {} has non-positive finite ammo {}", w.name, w.ammo);
        }
    }
    assert_eq!(
        WEAPON_DEFS.iter().find(|w| w.kind == WeaponKind::Scar).unwrap().ammo,
        -1,
        "SCAR should be the infinite-ammo starter weapon"
    );
}

#[test]
fn weapons_required_names_present() {
    let names: Vec<&str> = WEAPON_DEFS.iter().map(|w| w.name).collect();
    for required in ["SCAR-H", "FAMAS", "INTERVENTION", "RPG-7"] {
        assert!(names.contains(&required), "weapon name {:?} missing from {:?}", required, names);
    }
}

// ============================================================ CHARACTERS

#[test]
fn characters_four_defs_three_base_plus_secret_gentleman() {
    assert_eq!(CHAR_DEFS.len(), 4, "expected exactly 4 character defs");
    let base: Vec<&CharDef> = CHAR_DEFS.iter().filter(|c| !c.secret).collect();
    let secret: Vec<&CharDef> = CHAR_DEFS.iter().filter(|c| c.secret).collect();
    assert_eq!(base.len(), 3, "expected exactly 3 non-secret characters");
    assert_eq!(secret.len(), 1, "expected exactly 1 secret character");
    assert_eq!(secret[0].id, CharId::Gentleman, "secret character should be the Gentleman");
    assert!(secret[0].starts_life >= 1, "secret character should start with at least 1 extra life");
}

#[test]
fn characters_base_stats_pairwise_distinct() {
    let base: Vec<&CharDef> = CHAR_DEFS.iter().filter(|c| !c.secret).collect();
    for i in 0..base.len() {
        for j in (i + 1)..base.len() {
            let (a, b) = (base[i], base[j]);
            let stats = |c: &CharDef| (c.hp, c.speed, c.jump, c.dmg, c.fire_rate);
            assert_ne!(
                stats(a),
                stats(b),
                "characters {} and {} share identical stats",
                a.name, b.name
            );
        }
    }
}

// ============================================================ ENEMIES

#[test]
fn enemies_ten_defs_with_flying_and_positive_hp() {
    assert_eq!(ENEMY_DEFS.len(), 10, "expected exactly 10 enemy defs");
    assert!(ENEMY_DEFS.iter().any(|e| e.flying), "no flying enemy defined");
    for e in &ENEMY_DEFS {
        assert!(e.hp > 0.0, "enemy {} has non-positive hp {}", e.name, e.hp);
    }
}

// ============================================================ BOSSES

#[test]
fn bosses_ten_defs_positive_hp_distinct_names() {
    assert_eq!(BOSS_DEFS.len(), 10, "expected exactly 10 boss defs");
    for b in &BOSS_DEFS {
        assert!(b.hp > 0.0, "boss {} has non-positive hp {}", b.name, b.hp);
    }
    for i in 0..BOSS_DEFS.len() {
        for j in (i + 1)..BOSS_DEFS.len() {
            assert_ne!(BOSS_DEFS[i].name, BOSS_DEFS[j].name, "bosses {} and {} share a name", i, j);
        }
    }
}

#[test]
fn level_bosses_cover_all_ten_kinds_one_to_one() {
    let all_kinds = [
        BossKind::Mook, BossKind::Sniper, BossKind::Train, BossKind::Mech, BossKind::Reaper,
        BossKind::Frost, BossKind::Crusher, BossKind::Mutant, BossKind::Warden, BossKind::Kingpin,
    ];
    let lv = levels();
    for k in all_kinds {
        let count = lv.iter().take(10).filter(|l| l.boss == k).count();
        assert_eq!(count, 1, "boss kind {:?} assigned to {} main levels, expected exactly 1", k, count);
    }
    assert_eq!(lv.len(), 11, "expected a secret 11th level (GENTLE HQ)");
    assert_eq!(lv[10].index, 10);
    assert_eq!(lv[10].name, "GENTLE HQ");
}

// ============================================================ ACHIEVEMENTS

#[test]
fn achievements_ten_defs_unique_ids() {
    assert_eq!(ACHIEVEMENTS.len(), 10, "expected exactly 10 achievement defs");
    for i in 0..ACHIEVEMENTS.len() {
        for j in (i + 1)..ACHIEVEMENTS.len() {
            assert_ne!(ACHIEVEMENTS[i].id, ACHIEVEMENTS[j].id, "achievements {} and {} share id {:?}", i, j, ACHIEVEMENTS[i].id);
        }
    }
}

// ============================================================ SAVE DATA (no load()/save(): filesystem/localStorage)

#[test]
fn save_fresh_defaults() {
    let s = SaveData::fresh();
    assert_eq!(s.unlocked, 0, "fresh save should have unlocked == 0");
    assert!(s.ranking.is_empty(), "fresh save ranking should be empty");
}

#[test]
fn save_add_rank_sorts_desc_and_truncates_to_ten() {
    let mut s = SaveData::fresh();
    // Insert ascending so sorting must actually reorder.
    for i in 0..12 {
        s.add_rank(&format!("P{}", i), 100 + i as i32, 0, 0);
    }
    assert_eq!(s.ranking.len(), 10, "ranking should truncate to 10 entries, got {}", s.ranking.len());
    for w in s.ranking.windows(2) {
        assert!(w[0].score >= w[1].score, "ranking not sorted descending: {} before {}", w[0].score, w[1].score);
    }
    assert_eq!(s.ranking[0].score, 111, "highest score should be first");
    assert_eq!(s.ranking[9].score, 102, "lowest kept score should be 102 (top 10 of 12)");
}

#[test]
fn save_unlock_ach_returns_true_once() {
    let mut s = SaveData::fresh();
    assert!(s.unlock_ach("boss_slayer"), "first unlock should return true");
    assert!(!s.unlock_ach("boss_slayer"), "second unlock of the same id should return false");
    assert!(s.unlock_ach("konami"), "a different id should return true");
}

#[test]
fn save_initials_string_three_chars() {
    let s = SaveData::fresh();
    assert_eq!(s.initials_string().chars().count(), 3, "initials_string should be 3 characters");
}
