// Game data: characters (tech capos), MW2-inspired weapons, enemies, bosses, levels.
#![allow(dead_code)]

pub const VIEW_W: f32 = 480.0;
pub const VIEW_H: f32 = 270.0;
/// Total height of the credits reel content (drives scroll clamp + scrollbar).
pub const CREDITS_CONTENT_H: f32 = 552.0;
pub const GY: f32 = 224.0;
pub const HUD_H: f32 = 24.0;

// ============================================================ CHARACTERS
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CharId {
    Google,
    Apple,
    Nvidia,
    Gentleman,
}

pub const ALL_CHARS: [CharId; 4] = [CharId::Google, CharId::Apple, CharId::Nvidia, CharId::Gentleman];

#[derive(Clone, Copy)]
pub struct CharDef {
    pub id: CharId,
    pub name: &'static str,
    pub role: &'static str,
    pub company: &'static str,
    pub color: u32,
    pub colors: [u32; 4],
    pub hp: f32,
    pub speed: f32,
    pub jump: f32,
    pub dmg: f32,
    pub fire_rate: f32,
    pub ability_name: &'static str,
    pub ability_desc: &'static str,
    pub secret: bool,
    // ability tuning
    pub starts_life: i32,
    pub invuln_time: f32,
    pub dmg_taken: f32,
    pub powerup_mult: f32,
    pub bounce: i32,
    pub boss_dmg_mult: f32,
}

pub const CHAR_DEFS: [CharDef; 4] = [
    CharDef {
        id: CharId::Google,
        name: "EL BUSCADOR",
        role: "CAPO DE GOOGLE",
        company: "GOOGLE",
        color: 0x4285F4,
        colors: [0x4285F4, 0xEA4335, 0xFBBC05, 0x34A853],
        hp: 85.0,
        speed: 172.0,
        jump: 545.0,
        dmg: 0.85,
        fire_rate: 1.15,
        ability_name: "BUSQUEDA EN 4 COLORES",
        ability_desc: "SCAR-H: RAFAGA DE 4 BALAS DE COLORES.",
        secret: false,
        starts_life: 0,
        invuln_time: 1.5,
        dmg_taken: 1.0,
        powerup_mult: 1.0,
        bounce: 0,
        boss_dmg_mult: 1.0,
    },
    CharDef {
        id: CharId::Apple,
        name: "EL CORE",
        role: "CAPO DE APPLE",
        company: "APPLE",
        color: 0xE8E8F0,
        colors: [0xF5F5F7, 0xA2AAAD, 0x1D1D1F, 0x61BB46],
        hp: 120.0,
        speed: 150.0,
        jump: 520.0,
        dmg: 1.0,
        fire_rate: 0.95,
        ability_name: "ECOSISTEMA CERRADO",
        ability_desc: "RECIBE 25% MENOS DANO Y ESCUDOS MAS LARGOS.",
        secret: false,
        starts_life: 0,
        invuln_time: 2.6,
        dmg_taken: 0.75,
        powerup_mult: 1.5,
        bounce: 0,
        boss_dmg_mult: 1.0,
    },
    CharDef {
        id: CharId::Nvidia,
        name: "EL VERDE",
        role: "CAPO DE NVIDIA",
        company: "NVIDIA",
        color: 0x76B900,
        colors: [0x76B900, 0x1C1F1C, 0xB8B8B8, 0xE8FFB0],
        hp: 100.0,
        speed: 160.0,
        jump: 530.0,
        dmg: 1.1,
        fire_rate: 1.0,
        ability_name: "TRAZADO DE RAYOS",
        ability_desc: "BALAS QUE REBOTAN Y +20% DE DANO A JEFES.",
        secret: false,
        starts_life: 0,
        invuln_time: 1.6,
        dmg_taken: 1.0,
        powerup_mult: 1.0,
        bounce: 1,
        boss_dmg_mult: 1.2,
    },
    CharDef {
        id: CharId::Gentleman,
        name: "EL GENTLEMAN",
        role: "LIDER DE GENTLE",
        company: "GENTLE",
        color: 0x2DE2E6,
        colors: [0x1F6F6F, 0xFFD23F, 0xFF3D8B, 0x2DE2E6],
        hp: 110.0,
        speed: 165.0,
        jump: 540.0,
        dmg: 1.0,
        fire_rate: 1.05,
        ability_name: "CLEAN CODE",
        ability_desc: "POTENCIADORES X2 Y +1 VIDA INICIAL.",
        secret: true,
        starts_life: 1,
        invuln_time: 1.6,
        dmg_taken: 1.0,
        powerup_mult: 2.0,
        bounce: 0,
        boss_dmg_mult: 1.0,
    },
];

pub fn char_def(id: CharId) -> &'static CharDef {
    match id {
        CharId::Google => &CHAR_DEFS[0],
        CharId::Apple => &CHAR_DEFS[1],
        CharId::Nvidia => &CHAR_DEFS[2],
        CharId::Gentleman => &CHAR_DEFS[3],
    }
}

pub fn char_index(id: CharId) -> usize {
    match id {
        CharId::Google => 0,
        CharId::Apple => 1,
        CharId::Nvidia => 2,
        CharId::Gentleman => 3,
    }
}

// ============================================================ WEAPONS (MW2-inspired adaptations)
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WeaponKind {
    Scar,
    Acr,
    Famas,
    Striker,
    Intervention,
    Flamethrower,
    Rpg,
    M4,
    Ump,
    Ak,
    Tar,
    Wa2000,
    Barrett,
    Aa12,
    Minimi,
}

pub const ALL_WEAPONS: [WeaponKind; 15] = [
    WeaponKind::Scar,
    WeaponKind::Acr,
    WeaponKind::Famas,
    WeaponKind::Striker,
    WeaponKind::Intervention,
    WeaponKind::Flamethrower,
    WeaponKind::Rpg,
    WeaponKind::M4,
    WeaponKind::Ump,
    WeaponKind::Ak,
    WeaponKind::Tar,
    WeaponKind::Wa2000,
    WeaponKind::Barrett,
    WeaponKind::Aa12,
    WeaponKind::Minimi,
];

#[derive(Clone, Copy)]
pub struct WeaponDef {
    pub kind: WeaponKind,
    pub name: &'static str,
    pub cat: &'static str,
    pub dmg: f32,
    pub cooldown: f32,
    pub ammo: i32, // -1 = infinite
    pub speed: f32,
    pub life: f32,
    pub count: usize,
    pub spread: f32, // radians between shots
    pub pierce: bool,
    pub explosive: bool,
    pub flame: bool,
    pub bounce: i32,
    pub color: u32,
    pub size: f32,
    pub explosive_radius: f32,
    pub sfx: &'static str,
}

pub const WEAPON_DEFS: [WeaponDef; 15] = [
    WeaponDef {
        kind: WeaponKind::Scar,
        name: "SCAR-H",
        cat: "DISPARO CONVENCIONAL",
        dmg: 11.0,
        cooldown: 0.21,
        ammo: -1,
        speed: 520.0,
        life: 1.1,
        count: 1,
        spread: 0.0,
        pierce: false,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0xFFD23F,
        size: 2.5,
        explosive_radius: 0.0,
        sfx: "shoot",
    },
    WeaponDef {
        kind: WeaponKind::Acr,
        name: "ACR",
        cat: "ASALTO RAPIDO",
        dmg: 8.5,
        cooldown: 0.125,
        ammo: 160,
        speed: 560.0,
        life: 1.0,
        count: 1,
        spread: 0.0,
        pierce: false,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0x9AD0FF,
        size: 2.2,
        explosive_radius: 0.0,
        sfx: "shoot",
    },
    WeaponDef {
        kind: WeaponKind::Famas,
        name: "FAMAS",
        cat: "RAFAGA MULTIPLE",
        dmg: 8.0,
        cooldown: 0.25,
        ammo: 96,
        speed: 520.0,
        life: 0.9,
        count: 3,
        spread: 0.16,
        pierce: false,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0x2DE2E6,
        size: 2.5,
        explosive_radius: 0.0,
        sfx: "spread",
    },
    WeaponDef {
        kind: WeaponKind::Striker,
        name: "STRIKER",
        cat: "ESCOPETA AUTOMATICA",
        dmg: 6.0,
        cooldown: 0.38,
        ammo: 44,
        speed: 470.0,
        life: 0.42,
        count: 5,
        spread: 0.21,
        pierce: false,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0xFF7A1A,
        size: 2.0,
        explosive_radius: 0.0,
        sfx: "spread",
    },
    WeaponDef {
        kind: WeaponKind::Intervention,
        name: "INTERVENTION",
        cat: "LASER PERFORANTE",
        dmg: 24.0,
        cooldown: 0.24,
        ammo: 64,
        speed: 900.0,
        life: 0.75,
        count: 1,
        spread: 0.0,
        pierce: true,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0x7DF9FF,
        size: 3.2,
        explosive_radius: 0.0,
        sfx: "laser",
    },
    WeaponDef {
        kind: WeaponKind::Flamethrower,
        name: "LANZALLAMAS",
        cat: "FUEGO CORTO",
        dmg: 4.0,
        cooldown: 0.045,
        ammo: 240,
        speed: 300.0,
        life: 0.34,
        count: 1,
        spread: 0.35,
        pierce: false,
        explosive: false,
        flame: true,
        bounce: 0,
        color: 0xFF7A1A,
        size: 4.0,
        explosive_radius: 0.0,
        sfx: "flame",
    },
    WeaponDef {
        kind: WeaponKind::Rpg,
        name: "RPG-7",
        cat: "LANZACOHETES",
        dmg: 70.0,
        cooldown: 0.65,
        ammo: 18,
        speed: 340.0,
        life: 2.2,
        count: 1,
        spread: 0.0,
        pierce: false,
        explosive: true,
        flame: false,
        bounce: 0,
        color: 0xFF3D5A,
        size: 4.0,
        explosive_radius: 46.0,
        sfx: "rocket",
    },
    WeaponDef {
        kind: WeaponKind::M4,
        name: "M4A1",
        cat: "RIFLE EQUILIBRADO",
        dmg: 8.5,
        cooldown: 0.085,
        ammo: 220,
        speed: 580.0,
        life: 1.0,
        count: 1,
        spread: 0.0,
        pierce: false,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0x9AD0FF,
        size: 2.0,
        explosive_radius: 0.0,
        sfx: "shoot",
    },
    WeaponDef {
        kind: WeaponKind::Ump,
        name: "UMP45",
        cat: "SUBFUSIL RAPIDO",
        dmg: 6.0,
        cooldown: 0.06,
        ammo: 240,
        speed: 520.0,
        life: 0.8,
        count: 1,
        spread: 0.0,
        pierce: false,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0x2DE2E6,
        size: 1.8,
        explosive_radius: 0.0,
        sfx: "shoot",
    },
    WeaponDef {
        kind: WeaponKind::Ak,
        name: "AK-47",
        cat: "PESADO Y POTENTE",
        dmg: 16.0,
        cooldown: 0.16,
        ammo: 150,
        speed: 540.0,
        life: 1.0,
        count: 1,
        spread: 0.0,
        pierce: false,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0xFF9F43,
        size: 2.6,
        explosive_radius: 0.0,
        sfx: "shoot",
    },
    WeaponDef {
        kind: WeaponKind::Tar,
        name: "TAR-21",
        cat: "RAFAGA DOBLE",
        dmg: 9.0,
        cooldown: 0.14,
        ammo: 170,
        speed: 560.0,
        life: 1.0,
        count: 2,
        spread: 0.09,
        pierce: false,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0xB6FF5C,
        size: 2.0,
        explosive_radius: 0.0,
        sfx: "shoot",
    },
    WeaponDef {
        kind: WeaponKind::Wa2000,
        name: "WA2000",
        cat: "FRANCOTIRADOR PRECISO",
        dmg: 34.0,
        cooldown: 0.55,
        ammo: 30,
        speed: 900.0,
        life: 1.2,
        count: 1,
        spread: 0.0,
        pierce: true,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0xC77DFF,
        size: 2.4,
        explosive_radius: 0.0,
        sfx: "shoot",
    },
    WeaponDef {
        kind: WeaponKind::Barrett,
        name: "BARRETT .50",
        cat: "ANTIBLINDAJE PERFORANTE",
        dmg: 60.0,
        cooldown: 0.9,
        ammo: 16,
        speed: 1100.0,
        life: 1.3,
        count: 1,
        spread: 0.0,
        pierce: true,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0xFFD23F,
        size: 3.4,
        explosive_radius: 0.0,
        sfx: "shoot",
    },
    WeaponDef {
        kind: WeaponKind::Aa12,
        name: "AA-12",
        cat: "ESCOPETA AUTOMATICA",
        dmg: 5.5,
        cooldown: 0.14,
        ammo: 60,
        speed: 480.0,
        life: 0.42,
        count: 5,
        spread: 0.16,
        pierce: false,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0xFF5C5C,
        size: 2.0,
        explosive_radius: 0.0,
        sfx: "shoot",
    },
    WeaponDef {
        kind: WeaponKind::Minimi,
        name: "MINIMI",
        cat: "AMETRALLADORA LIGERA",
        dmg: 7.5,
        cooldown: 0.055,
        ammo: 300,
        speed: 560.0,
        life: 0.95,
        count: 1,
        spread: 0.12,
        pierce: false,
        explosive: false,
        flame: false,
        bounce: 0,
        color: 0x6BFF6B,
        size: 2.0,
        explosive_radius: 0.0,
        sfx: "shoot",
    },
];

pub fn weapon_def(k: WeaponKind) -> &'static WeaponDef {
    WEAPON_DEFS.iter().find(|w| w.kind == k).unwrap()
}

pub fn weapon_index(k: WeaponKind) -> usize {
    ALL_WEAPONS.iter().position(|w| *w == k).unwrap_or(0)
}

pub const PICKUP_WEAPONS: [WeaponKind; 14] = [
    WeaponKind::Famas,
    WeaponKind::Striker,
    WeaponKind::Intervention,
    WeaponKind::Flamethrower,
    WeaponKind::Rpg,
    WeaponKind::Acr,
    WeaponKind::M4,
    WeaponKind::Ump,
    WeaponKind::Ak,
    WeaponKind::Tar,
    WeaponKind::Wa2000,
    WeaponKind::Barrett,
    WeaponKind::Aa12,
    WeaponKind::Minimi,
];

// ============================================================ ENEMIES
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind {
    Thug,
    Gunner,
    Sniper,
    Drone,
    Bomber,
    Brute,
    Turret,
    Mutant,
    Biker,
    Kamikaze,
}

#[derive(Clone, Copy)]
pub struct EnemyDef {
    pub kind: EnemyKind,
    pub hp: f32,
    pub speed: f32,
    pub score: i32,
    pub w: f32,
    pub h: f32,
    pub flying: bool,
    pub name: &'static str,
}

pub const ENEMY_DEFS: [EnemyDef; 10] = [
    EnemyDef { kind: EnemyKind::Thug, hp: 32.0, speed: 88.0, score: 100, w: 14.0, h: 32.0, flying: false, name: "MATON" },
    EnemyDef { kind: EnemyKind::Gunner, hp: 30.0, speed: 66.0, score: 150, w: 14.0, h: 32.0, flying: false, name: "FUSILERO" },
    EnemyDef { kind: EnemyKind::Sniper, hp: 26.0, speed: 0.0, score: 200, w: 14.0, h: 28.0, flying: false, name: "FRANCOTIRADOR" },
    EnemyDef { kind: EnemyKind::Drone, hp: 20.0, speed: 95.0, score: 150, w: 18.0, h: 12.0, flying: true, name: "DRON" },
    EnemyDef { kind: EnemyKind::Bomber, hp: 34.0, speed: 56.0, score: 200, w: 14.0, h: 32.0, flying: false, name: "BOMBARDERO" },
    EnemyDef { kind: EnemyKind::Brute, hp: 130.0, speed: 50.0, score: 300, w: 24.0, h: 42.0, flying: false, name: "BRUTO" },
    EnemyDef { kind: EnemyKind::Turret, hp: 90.0, speed: 0.0, score: 250, w: 20.0, h: 24.0, flying: false, name: "TORRETA" },
    EnemyDef { kind: EnemyKind::Mutant, hp: 55.0, speed: 105.0, score: 250, w: 18.0, h: 32.0, flying: false, name: "MUTANTE" },
    EnemyDef { kind: EnemyKind::Biker, hp: 65.0, speed: 195.0, score: 250, w: 36.0, h: 34.0, flying: false, name: "MOTOQUERO" },
    EnemyDef { kind: EnemyKind::Kamikaze, hp: 18.0, speed: 150.0, score: 120, w: 12.0, h: 30.0, flying: false, name: "KAMIKAZE" },
];

pub fn enemy_def(k: EnemyKind) -> &'static EnemyDef {
    ENEMY_DEFS.iter().find(|e| e.kind == k).unwrap()
}

// ============================================================ BOSSES
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BossKind {
    Mook,
    Sniper,
    Train,
    Mech,
    Reaper,
    Frost,
    Crusher,
    Mutant,
    Warden,
    Kingpin,
}

#[derive(Clone, Copy)]
pub struct BossDef {
    pub kind: BossKind,
    pub name: &'static str,
    pub title: &'static str,
    pub hp: f32,
    pub w: f32,
    pub h: f32,
}

pub const BOSS_DEFS: [BossDef; 10] = [
    BossDef { kind: BossKind::Mook, name: "EL MATON DEL BRONX", title: "CAPO DE MANZANA", hp: 340.0, w: 44.0, h: 58.0 },
    BossDef { kind: BossKind::Sniper, name: "EL FRANCOTIRADOR", title: "DUENO DE LOS TEJADOS", hp: 300.0, w: 34.0, h: 46.0 },
    BossDef { kind: BossKind::Train, name: "EL TREN FANTASMA", title: "LINEA G SIN FRENOS", hp: 380.0, w: 96.0, h: 50.0 },
    BossDef { kind: BossKind::Mech, name: "MECHANO-WARDEN", title: "COMISARIA BLINDADA", hp: 430.0, w: 64.0, h: 78.0 },
    BossDef { kind: BossKind::Reaper, name: "EL SEGADOR DEL PUENTE", title: "REY DE LA AUTOPISTA", hp: 400.0, w: 80.0, h: 48.0 },
    BossDef { kind: BossKind::Frost, name: "LA REINA DEL HIELO", title: "DUENA DEL INVIERNO", hp: 430.0, w: 40.0, h: 54.0 },
    BossDef { kind: BossKind::Crusher, name: "EL APLASTADOR", title: "BRAZO DEL PUERTO", hp: 470.0, w: 80.0, h: 90.0 },
    BossDef { kind: BossKind::Mutant, name: "ALFA MUTANTE", title: "EXPERIMENTO 8", hp: 500.0, w: 56.0, h: 64.0 },
    BossDef { kind: BossKind::Warden, name: "GUARDIAN CERO-G", title: "CENTINELA DE LA TORRE", hp: 520.0, w: 48.0, h: 60.0 },
    BossDef { kind: BossKind::Kingpin, name: "EL REY DEL SINDICATO", title: "DUENO DEL ASFALTO", hp: 720.0, w: 60.0, h: 70.0 },
];

pub fn boss_def(k: BossKind) -> &'static BossDef {
    BOSS_DEFS.iter().find(|b| b.kind == k).unwrap()
}

// ============================================================ AUDIO
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MusicId {
    Title,
    L1,
    L2,
    L3,
    L4,
    L5,
    L6,
    L7,
    L8,
    L9,
    L10,
    Boss,
    BossFinal,
}

// ============================================================ THEMES
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeId {
    Bronx,
    Rooftops,
    Subway,
    Precinct,
    Bridge,
    Winter,
    Warehouse,
    Lab,
    Tower,
    Fortress,
}

// ============================================================ LEVELS
#[derive(Clone, Copy, Debug)]
pub enum PlatKind {
    OneWay,
    Solid,
    /// horizontal oscillation: base_x + sin(t * speed + phase) * dist
    MoveX(f32, f32, f32),
    /// vertical oscillation: base_y + sin(t * speed + phase) * dist
    MoveY(f32, f32, f32),
    /// conveyor belt: dir = +1 / -1
    Conveyor(f32),
}

#[derive(Clone, Copy, Debug)]
pub struct PlatformDef {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: PlatKind,
}

#[derive(Clone, Copy, Debug)]
pub enum HazardKind {
    Spike,
    Laser(f32),
    Acid,
}

#[derive(Clone, Copy, Debug)]
pub struct HazardDef {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: HazardKind,
}

#[derive(Clone, Copy, Debug)]
pub enum Drop {
    Weapon(WeaponKind),
    Health,
    Speed,
    Shield,
    Life,
}

#[derive(Clone, Copy, Debug)]
pub struct CrateDef {
    pub x: f32,
    pub drop: Drop,
}

#[derive(Clone, Copy, Debug)]
pub struct SpawnDef {
    pub x: f32,
    pub y: Option<f32>,
    pub kind: EnemyKind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mechanic {
    None,
    Slippery,
    LowGravity,
    Vehicles,
}

#[derive(Clone)]
pub struct LevelDef {
    pub index: usize,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub intro: &'static str,
    pub theme: ThemeId,
    pub width: f32,
    pub seed: u32,
    pub grounds: Vec<(f32, f32)>,
    pub platforms: Vec<PlatformDef>,
    pub hazards: Vec<HazardDef>,
    pub spawns: Vec<SpawnDef>,
    pub crates: Vec<CrateDef>,
    pub barrels: Vec<f32>,
    pub checkpoints: Vec<f32>,
    pub tag: (f32, f32),
    pub boss: BossKind,
    pub mechanic: Mechanic,
    pub music: MusicId,
    pub boss_music: MusicId,
    pub gravity: f32,
    pub vehicles: bool,
}

impl LevelDef {
    pub fn arena_x(&self) -> f32 {
        self.width - VIEW_W
    }
    pub fn boss_trigger_x(&self) -> f32 {
        self.width - 340.0
    }
    pub fn ground_y_at(&self, x: f32) -> Option<f32> {
        for (a, b) in &self.grounds {
            if x >= *a && x <= *b {
                return Some(GY);
            }
        }
        None
    }
}

use EnemyKind::*;
use WeaponKind::*;

fn p1(x: f32, y: f32, w: f32) -> PlatformDef {
    PlatformDef { x, y, w, h: 8.0, kind: PlatKind::OneWay }
}
fn pmy(x: f32, y: f32, w: f32, dist: f32, speed: f32, phase: f32) -> PlatformDef {
    PlatformDef { x, y, w, h: 10.0, kind: PlatKind::MoveY(dist, speed, phase) }
}
fn pmx(x: f32, y: f32, w: f32, dist: f32, speed: f32, phase: f32) -> PlatformDef {
    PlatformDef { x, y, w, h: 10.0, kind: PlatKind::MoveX(dist, speed, phase) }
}
fn pc(x: f32, y: f32, w: f32, dir: f32) -> PlatformDef {
    PlatformDef { x, y, w, h: 10.0, kind: PlatKind::Conveyor(dir) }
}
fn sp(x: f32, kind: EnemyKind) -> SpawnDef {
    SpawnDef { x, y: None, kind }
}
fn spy(x: f32, y: f32, kind: EnemyKind) -> SpawnDef {
    SpawnDef { x, y: Some(y), kind }
}
fn cr(x: f32, drop: Drop) -> CrateDef {
    CrateDef { x, drop }
}
fn hz(x: f32, y: f32, w: f32, h: f32, kind: HazardKind) -> HazardDef {
    HazardDef { x, y, w, h, kind }
}

pub fn build_levels() -> Vec<LevelDef> {
    let mut v: Vec<LevelDef> = Vec::new();

    // ---------------- LEVEL 1: EL BRONX ----------------
    v.push(LevelDef {
        index: 0,
        name: "EL BRONX",
        subtitle: "BLOQUE DE ARRANQUE",
        intro: "EL SINDICATO COBRA PEAJE EN EL BRONX Y BORRO LOS GRAFITIS DEL BARRIO. PRIMER GOLPE: DEVOLVE LA MANZANA.",
        theme: ThemeId::Bronx,
        width: 3600.0,
        seed: 11,
        grounds: vec![(0.0, 3600.0)],
        platforms: vec![p1(420.0, 170.0, 120.0), p1(760.0, 148.0, 96.0), p1(1180.0, 170.0, 140.0), p1(1900.0, 150.0, 110.0), p1(2400.0, 170.0, 120.0), p1(2850.0, 150.0, 100.0)],
        hazards: vec![],
        spawns: vec![
            sp(520.0, Thug), sp(700.0, Thug), sp(980.0, Thug), sp(1320.0, Thug), sp(1720.0, Thug), sp(2050.0, Thug),
            sp(1150.0, Gunner), sp(1600.0, Gunner), sp(2250.0, Gunner), sp(2650.0, Gunner),
            sp(1900.0, Bomber), sp(2800.0, Bomber), sp(2100.0, Drone), sp(3000.0, Drone), sp(2500.0, Kamikaze),
        ],
        crates: vec![
            cr(380.0, Drop::Weapon(Famas)), cr(900.0, Drop::Health), cr(1050.0, Drop::Weapon(Striker)), cr(1420.0, Drop::Weapon(Intervention)),
            cr(2050.0, Drop::Speed), cr(2300.0, Drop::Weapon(Acr)), cr(2620.0, Drop::Weapon(Flamethrower)), cr(3000.0, Drop::Weapon(Rpg)), cr(3060.0, Drop::Shield), cr(3120.0, Drop::Weapon(M4)),
        ],
        barrels: vec![600.0, 1800.0],
        checkpoints: vec![1200.0, 2300.0],
        tag: (778.0, 132.0),
        boss: BossKind::Mook,
        mechanic: Mechanic::None,
        music: MusicId::L1,
        boss_music: MusicId::Boss,
        gravity: 1500.0,
        vehicles: false,
    });

    // ---------------- LEVEL 2: TEJADOS DEL BARRIO ----------------
    v.push(LevelDef {
        index: 1,
        name: "TEJADOS DEL BARRIO",
        subtitle: "FRANCOTIRADORES EN LAS ALTURAS",
        intro: "FRANCOTIRADORES DEL SINDICATO VIGILAN EL BARRIO DESDE LOS TEJADOS. SUBI POR LAS AZOTEAS Y BAJA A CADA UNO.",
        theme: ThemeId::Rooftops,
        width: 4000.0,
        seed: 23,
        grounds: vec![(0.0, 900.0), (980.0, 1900.0), (1980.0, 2900.0), (2980.0, 4000.0)],
        platforms: vec![p1(300.0, 140.0, 90.0), p1(600.0, 110.0, 80.0), p1(1200.0, 130.0, 90.0), p1(1500.0, 160.0, 100.0), p1(2200.0, 120.0, 90.0), p1(2500.0, 150.0, 100.0), p1(3200.0, 140.0, 90.0)],
        hazards: vec![],
        spawns: vec![
            sp(420.0, Thug), sp(700.0, Thug), sp(1300.0, Thug), sp(1750.0, Thug), sp(2100.0, Thug), sp(2600.0, Thug), sp(3100.0, Thug),
            sp(560.0, Gunner), sp(1450.0, Gunner), sp(2300.0, Gunner), sp(3050.0, Gunner),
            spy(345.0, 140.0, Sniper), spy(640.0, 110.0, Sniper), spy(1245.0, 130.0, Sniper), spy(2245.0, 120.0, Sniper),
            sp(1000.0, Drone), sp(1900.0, Drone), sp(2700.0, Drone), sp(3300.0, Drone),
            sp(1650.0, Bomber), sp(2800.0, Bomber), sp(2000.0, Kamikaze), sp(3200.0, Kamikaze),
        ],
        crates: vec![
            cr(250.0, Drop::Weapon(Famas)), cr(520.0, Drop::Health), cr(1000.0, Drop::Weapon(Acr)), cr(1100.0, Drop::Weapon(Intervention)),
            cr(1800.0, Drop::Speed), cr(2350.0, Drop::Weapon(Striker)), cr(2700.0, Drop::Shield), cr(3300.0, Drop::Weapon(Rpg)), cr(3350.0, Drop::Weapon(Flamethrower)), cr(3600.0, Drop::Weapon(Ump)),
        ],
        barrels: vec![500.0, 2500.0],
        checkpoints: vec![1050.0, 2300.0, 3200.0],
        tag: (1218.0, 114.0),
        boss: BossKind::Sniper,
        mechanic: Mechanic::None,
        music: MusicId::L2,
        boss_music: MusicId::Boss,
        gravity: 1500.0,
        vehicles: false,
    });

    // ---------------- LEVEL 3: SUBWAY FANTASMA ----------------
    v.push(LevelDef {
        index: 2,
        name: "SUBWAY FANTASMA",
        subtitle: "PLATAFORMAS MOVILES",
        intro: "QUIEN CONTROLA EL SUBWAY CONTROLA LA CIUDAD. EL TREN FANTASMA NO FRENA: SALTA ENTRE VAGONES SOBRE LAS VIAS.",
        theme: ThemeId::Subway,
        width: 4200.0,
        seed: 31,
        grounds: vec![(0.0, 1000.0), (1140.0, 1760.0), (1960.0, 2600.0), (2760.0, 3400.0), (3540.0, 4200.0)],
        platforms: vec![
            p1(300.0, 150.0, 100.0), p1(700.0, 120.0, 90.0), pmy(1500.0, 170.0, 90.0, 40.0, 1.4, 0.0), p1(2160.0, 150.0, 90.0), p1(3000.0, 130.0, 90.0), p1(3700.0, 150.0, 90.0),
            pmx(1030.0, 205.0, 90.0, 34.0, 1.2, 0.0), pmx(1790.0, 195.0, 100.0, 60.0, 1.0, 0.0), pmx(2630.0, 200.0, 90.0, 40.0, 1.3, 0.0), pmx(3430.0, 195.0, 90.0, 34.0, 1.1, 0.0),
        ],
        hazards: vec![],
        spawns: vec![
            sp(420.0, Thug), sp(800.0, Thug), sp(1250.0, Thug), sp(1600.0, Thug), sp(2050.0, Thug), sp(2450.0, Thug), sp(2900.0, Thug), sp(3300.0, Thug), sp(3750.0, Thug),
            sp(560.0, Gunner), sp(1300.0, Gunner), sp(2100.0, Gunner), sp(3000.0, Gunner), sp(3650.0, Gunner),
            spy(350.0, 150.0, Turret), spy(2205.0, 150.0, Turret), spy(3745.0, 150.0, Turret),
            sp(900.0, Drone), sp(1800.0, Drone), sp(2700.0, Drone), sp(3500.0, Drone),
            sp(1500.0, Bomber), sp(2850.0, Bomber), sp(2000.0, Kamikaze), sp(3250.0, Kamikaze),
        ],
        crates: vec![
            cr(260.0, Drop::Weapon(Acr)), cr(640.0, Drop::Health), cr(1450.0, Drop::Weapon(Intervention)), cr(1990.0, Drop::Speed), cr(2300.0, Drop::Weapon(Famas)),
            cr(2950.0, Drop::Shield), cr(3350.0, Drop::Weapon(Flamethrower)), cr(3680.0, Drop::Weapon(Rpg)), cr(3800.0, Drop::Health), cr(3880.0, Drop::Weapon(Tar)),
        ],
        barrels: vec![500.0, 2300.0],
        checkpoints: vec![1200.0, 2000.0, 2800.0, 3600.0],
        tag: (718.0, 104.0),
        boss: BossKind::Train,
        mechanic: Mechanic::None,
        music: MusicId::L3,
        boss_music: MusicId::Boss,
        gravity: 1500.0,
        vehicles: false,
    });

    // ---------------- LEVEL 4: COMISARIA BLINDADA ----------------
    v.push(LevelDef {
        index: 3,
        name: "COMISARIA BLINDADA",
        subtitle: "TRAMPAS Y TORRETAS",
        intro: "COMPRARON LA COMISARIA: TORRETAS, LASERES Y BRUTOS CON ESCUDO. LOS COHETES SON TU MEJOR ARMA.",
        theme: ThemeId::Precinct,
        width: 4200.0,
        seed: 41,
        grounds: vec![(0.0, 4200.0)],
        platforms: vec![p1(420.0, 170.0, 110.0), p1(760.0, 140.0, 90.0), p1(1450.0, 160.0, 100.0), p1(1950.0, 140.0, 90.0), p1(2350.0, 170.0, 110.0), p1(2750.0, 140.0, 90.0), p1(3250.0, 160.0, 100.0)],
        hazards: vec![
            hz(900.0, 214.0, 48.0, 10.0, HazardKind::Spike), hz(1600.0, 214.0, 64.0, 10.0, HazardKind::Spike), hz(2500.0, 214.0, 48.0, 10.0, HazardKind::Spike),
            hz(1300.0, 150.0, 8.0, 74.0, HazardKind::Laser(0.0)), hz(2200.0, 140.0, 8.0, 84.0, HazardKind::Laser(1.7)), hz(3000.0, 150.0, 8.0, 74.0, HazardKind::Laser(3.1)),
        ],
        spawns: vec![
            sp(520.0, Gunner), sp(800.0, Gunner), sp(1250.0, Gunner), sp(1750.0, Gunner), sp(2150.0, Gunner), sp(2600.0, Gunner), sp(3050.0, Gunner), sp(3400.0, Gunner),
            sp(600.0, Thug), sp(1000.0, Thug), sp(1500.0, Thug), sp(2000.0, Thug), sp(2400.0, Thug), sp(2900.0, Thug), sp(3300.0, Thug),
            sp(1100.0, Brute), sp(1850.0, Brute), sp(2700.0, Brute), sp(3150.0, Brute),
            spy(470.0, 170.0, Turret), spy(1500.0, 160.0, Turret), spy(2800.0, 140.0, Turret),
            sp(1400.0, Kamikaze), sp(2550.0, Kamikaze), sp(3350.0, Kamikaze),
            sp(1650.0, Drone), sp(2300.0, Drone), sp(3100.0, Drone), sp(2050.0, Bomber), sp(3200.0, Bomber),
        ],
        crates: vec![
            cr(300.0, Drop::Weapon(Famas)), cr(700.0, Drop::Health), cr(1150.0, Drop::Weapon(Intervention)), cr(1700.0, Drop::Shield), cr(2100.0, Drop::Weapon(Striker)),
            cr(2600.0, Drop::Speed), cr(3020.0, Drop::Weapon(Rpg)), cr(3350.0, Drop::Weapon(Flamethrower)), cr(3450.0, Drop::Health), cr(3520.0, Drop::Weapon(Ak)),
        ],
        barrels: vec![1500.0, 2400.0],
        checkpoints: vec![1300.0, 2250.0, 3200.0],
        tag: (1968.0, 124.0),
        boss: BossKind::Mech,
        mechanic: Mechanic::None,
        music: MusicId::L4,
        boss_music: MusicId::Boss,
        gravity: 1500.0,
        vehicles: false,
    });

    // ---------------- LEVEL 5: PUENTE ATASCADO ----------------
    v.push(LevelDef {
        index: 4,
        name: "PUENTE ATASCADO",
        subtitle: "VEHICULOS ENEMIGOS",
        intro: "EL PUENTE ESTA ATASCADO Y LOS MOTOQUEROS DEL SINDICATO COBRAN PEAJE. ABRITE PASO A TODA VELOCIDAD.",
        theme: ThemeId::Bridge,
        width: 4600.0,
        seed: 53,
        grounds: vec![(0.0, 4600.0)],
        platforms: vec![p1(500.0, 150.0, 130.0), p1(1100.0, 140.0, 120.0), p1(1800.0, 150.0, 130.0), p1(2500.0, 140.0, 120.0), p1(3200.0, 150.0, 130.0), p1(3900.0, 140.0, 120.0)],
        hazards: vec![],
        spawns: vec![
            spy(545.0, 150.0, Gunner), spy(1145.0, 140.0, Gunner), spy(1845.0, 150.0, Gunner), spy(2545.0, 140.0, Gunner), spy(3245.0, 150.0, Gunner), spy(3945.0, 140.0, Gunner),
            sp(650.0, Thug), sp(1300.0, Thug), sp(2000.0, Thug), sp(2800.0, Thug), sp(3500.0, Thug),
            sp(900.0, Bomber), sp(1700.0, Bomber), sp(2400.0, Bomber), sp(3100.0, Bomber),
            sp(1500.0, Drone), sp(2200.0, Drone), sp(3000.0, Drone), sp(3700.0, Drone),
            sp(1600.0, Brute), sp(2950.0, Brute), sp(1900.0, Kamikaze), sp(3300.0, Kamikaze),
        ],
        crates: vec![
            cr(320.0, Drop::Weapon(Acr)), cr(800.0, Drop::Health), cr(1250.0, Drop::Weapon(Intervention)), cr(1750.0, Drop::Speed), cr(2350.0, Drop::Weapon(Famas)),
            cr(2700.0, Drop::Shield), cr(3150.0, Drop::Weapon(Rpg)), cr(3550.0, Drop::Weapon(Striker)), cr(4000.0, Drop::Weapon(Flamethrower)), cr(4050.0, Drop::Health), cr(4120.0, Drop::Weapon(Wa2000)),
        ],
        barrels: vec![1200.0, 3000.0],
        checkpoints: vec![1200.0, 2400.0, 3600.0],
        tag: (1818.0, 134.0),
        boss: BossKind::Reaper,
        mechanic: Mechanic::Vehicles,
        music: MusicId::L5,
        boss_music: MusicId::Boss,
        gravity: 1500.0,
        vehicles: true,
    });

    // ---------------- LEVEL 6: INVIERNO EN LA CIUDAD ----------------
    v.push(LevelDef {
        index: 5,
        name: "INVIERNO EN LA CIUDAD",
        subtitle: "SUPERFICIES RESBALADIZAS",
        intro: "EL SINDICATO CORTO LA CALEFACCION DEL BARRIO EN PLENO INVIERNO. EL HIELO ES TU ENEMIGO: FRENA CON TIEMPO.",
        theme: ThemeId::Winter,
        width: 4000.0,
        seed: 61,
        grounds: vec![(0.0, 4000.0)],
        platforms: vec![p1(400.0, 160.0, 110.0), p1(900.0, 140.0, 100.0), p1(1500.0, 160.0, 120.0), p1(2200.0, 140.0, 100.0), p1(2800.0, 160.0, 110.0), p1(3300.0, 140.0, 90.0)],
        hazards: vec![],
        spawns: vec![
            sp(500.0, Thug), sp(800.0, Thug), sp(1300.0, Thug), sp(1800.0, Thug), sp(2300.0, Thug), sp(2700.0, Thug), sp(3200.0, Thug),
            sp(600.0, Gunner), sp(1100.0, Gunner), sp(1600.0, Gunner), sp(2100.0, Gunner), sp(2600.0, Gunner), sp(3000.0, Gunner), sp(3500.0, Gunner),
            sp(1000.0, Brute), sp(2000.0, Brute), sp(2900.0, Brute), sp(1400.0, Bomber), sp(2400.0, Bomber), sp(3300.0, Bomber),
            sp(1700.0, Drone), sp(2500.0, Drone), sp(3400.0, Drone), sp(1900.0, Kamikaze), sp(2800.0, Kamikaze),
            spy(950.0, 140.0, Sniper), spy(2250.0, 140.0, Sniper),
        ],
        crates: vec![
            cr(280.0, Drop::Weapon(Famas)), cr(700.0, Drop::Health), cr(1150.0, Drop::Weapon(Intervention)), cr(1600.0, Drop::Shield), cr(2050.0, Drop::Weapon(Striker)),
            cr(2500.0, Drop::Speed), cr(2950.0, Drop::Weapon(Flamethrower)), cr(3350.0, Drop::Weapon(Rpg)), cr(3450.0, Drop::Health), cr(3550.0, Drop::Weapon(Aa12)),
        ],
        barrels: vec![800.0, 2100.0],
        checkpoints: vec![1100.0, 2200.0, 3300.0],
        tag: (1518.0, 144.0),
        boss: BossKind::Frost,
        mechanic: Mechanic::Slippery,
        music: MusicId::L6,
        boss_music: MusicId::Boss,
        gravity: 1500.0,
        vehicles: false,
    });

    // ---------------- LEVEL 7: DEPOSITO DEL PUERTO ----------------
    v.push(LevelDef {
        index: 6,
        name: "DEPOSITO DEL PUERTO",
        subtitle: "CINTAS TRANSPORTADORAS",
        intro: "EN EL DEPOSITO DEL PUERTO GUARDAN LO QUE LE ROBARON A LA CIUDAD. LAS CINTAS NO PERDONAN.",
        theme: ThemeId::Warehouse,
        width: 4400.0,
        seed: 71,
        grounds: vec![(0.0, 4400.0)],
        platforms: vec![
            pc(500.0, 180.0, 140.0, 1.0), pc(900.0, 150.0, 140.0, -1.0), pc(1400.0, 170.0, 150.0, 1.0), pc(2000.0, 150.0, 140.0, -1.0), pc(2600.0, 180.0, 150.0, 1.0), pc(3200.0, 150.0, 140.0, -1.0), pc(3700.0, 170.0, 120.0, 1.0),
            p1(1700.0, 130.0, 80.0), p1(2900.0, 120.0, 80.0),
        ],
        hazards: vec![],
        spawns: vec![
            sp(600.0, Thug), sp(1000.0, Thug), sp(1500.0, Thug), sp(2100.0, Thug), sp(2700.0, Thug), sp(3300.0, Thug), sp(3800.0, Thug),
            sp(700.0, Gunner), sp(1300.0, Gunner), sp(1900.0, Gunner), sp(2500.0, Gunner), sp(3100.0, Gunner), sp(3600.0, Gunner), sp(4000.0, Gunner),
            sp(1150.0, Brute), sp(2250.0, Brute), sp(3450.0, Brute), sp(1600.0, Kamikaze), sp(2900.0, Kamikaze), sp(3900.0, Kamikaze),
            sp(1750.0, Drone), sp(2850.0, Drone), sp(3750.0, Drone), spy(1740.0, 130.0, Turret), spy(2940.0, 120.0, Turret),
        ],
        crates: vec![
            cr(300.0, Drop::Weapon(Famas)), cr(650.0, Drop::Health), cr(1100.0, Drop::Weapon(Intervention)), cr(1600.0, Drop::Speed), cr(1900.0, Drop::Shield),
            cr(2350.0, Drop::Weapon(Striker)), cr(2800.0, Drop::Weapon(Rpg)), cr(3350.0, Drop::Weapon(Flamethrower)), cr(3950.0, Drop::Weapon(Acr)), cr(4000.0, Drop::Health), cr(4060.0, Drop::Weapon(Minimi)),
        ],
        barrels: vec![900.0, 2100.0, 3300.0],
        checkpoints: vec![1200.0, 2400.0, 3500.0],
        tag: (2918.0, 104.0),
        boss: BossKind::Crusher,
        mechanic: Mechanic::None,
        music: MusicId::L7,
        boss_music: MusicId::Boss,
        gravity: 1500.0,
        vehicles: false,
    });

    // ---------------- LEVEL 8: LABORATORIO SUBTERRANEO ----------------
    v.push(LevelDef {
        index: 7,
        name: "LABORATORIO SUBTERRANEO",
        subtitle: "ENEMIGOS MUTANTES",
        intro: "BAJO LA CIUDAD, EL SINDICATO MUTO A SUS COBRADORES EN UN LABORATORIO TOXICO. CUIDADO CON EL ACIDO.",
        theme: ThemeId::Lab,
        width: 4400.0,
        seed: 83,
        grounds: vec![(0.0, 4400.0)],
        platforms: vec![p1(420.0, 160.0, 110.0), p1(850.0, 130.0, 90.0), p1(1500.0, 160.0, 110.0), p1(1950.0, 130.0, 90.0), p1(2600.0, 160.0, 110.0), p1(3050.0, 130.0, 90.0), p1(3650.0, 160.0, 100.0)],
        hazards: vec![hz(1200.0, 214.0, 56.0, 10.0, HazardKind::Acid), hz(2300.0, 214.0, 64.0, 10.0, HazardKind::Acid), hz(3300.0, 214.0, 56.0, 10.0, HazardKind::Acid)],
        spawns: vec![
            sp(520.0, Mutant), sp(750.0, Mutant), sp(1100.0, Mutant), sp(1450.0, Mutant), sp(1850.0, Mutant), sp(2200.0, Mutant), sp(2600.0, Mutant), sp(2950.0, Mutant), sp(3350.0, Mutant), sp(3750.0, Mutant),
            sp(650.0, Gunner), sp(1350.0, Gunner), sp(2100.0, Gunner), sp(2900.0, Gunner), sp(3600.0, Gunner),
            sp(900.0, Drone), sp(1700.0, Drone), sp(2500.0, Drone), sp(3300.0, Drone), sp(3900.0, Drone),
            sp(1600.0, Bomber), sp(2400.0, Bomber), sp(3100.0, Bomber), sp(2050.0, Brute), sp(3500.0, Brute),
            sp(1800.0, Kamikaze), sp(2800.0, Kamikaze), sp(3800.0, Kamikaze),
            spy(470.0, 160.0, Turret), spy(2000.0, 130.0, Turret), spy(3100.0, 130.0, Turret),
        ],
        crates: vec![
            cr(300.0, Drop::Weapon(Famas)), cr(600.0, Drop::Health), cr(1000.0, Drop::Weapon(Intervention)), cr(1550.0, Drop::Speed), cr(2000.0, Drop::Shield),
            cr(2450.0, Drop::Weapon(Striker)), cr(2850.0, Drop::Weapon(Flamethrower)), cr(3400.0, Drop::Weapon(Rpg)), cr(3850.0, Drop::Weapon(Acr)), cr(3900.0, Drop::Health), cr(3960.0, Drop::Weapon(Barrett)),
        ],
        barrels: vec![1700.0, 2700.0],
        checkpoints: vec![1250.0, 2450.0, 3550.0],
        tag: (1968.0, 114.0),
        boss: BossKind::Mutant,
        mechanic: Mechanic::None,
        music: MusicId::L8,
        boss_music: MusicId::Boss,
        gravity: 1500.0,
        vehicles: false,
    });

    // ---------------- LEVEL 9: TORRE CERO-G ----------------
    v.push(LevelDef {
        index: 8,
        name: "TORRE CERO-G",
        subtitle: "GRAVEDAD REDUCIDA",
        intro: "LA TORRE DE ANTENAS DEL SINDICATO GIRA EN GRAVEDAD REDUCIDA. LOS SALTOS SON ETERNOS: APROVECHALOS.",
        theme: ThemeId::Tower,
        width: 4200.0,
        seed: 97,
        grounds: vec![(0.0, 4200.0)],
        platforms: vec![p1(380.0, 170.0, 100.0), p1(700.0, 130.0, 90.0), p1(1050.0, 100.0, 90.0), p1(1400.0, 150.0, 100.0), p1(1800.0, 110.0, 90.0), p1(2200.0, 150.0, 100.0), p1(2600.0, 110.0, 90.0), p1(3000.0, 150.0, 100.0), p1(3400.0, 120.0, 90.0), p1(3750.0, 160.0, 90.0)],
        hazards: vec![],
        spawns: vec![
            sp(500.0, Gunner), sp(900.0, Gunner), sp(1300.0, Gunner), sp(1700.0, Gunner), sp(2100.0, Gunner), sp(2500.0, Gunner), sp(2900.0, Gunner), sp(3300.0, Gunner), sp(3700.0, Gunner),
            spy(745.0, 130.0, Sniper), spy(1095.0, 100.0, Sniper), spy(1845.0, 110.0, Sniper), spy(2645.0, 110.0, Sniper), spy(3445.0, 120.0, Sniper),
            sp(600.0, Drone), sp(1200.0, Drone), sp(1600.0, Drone), sp(2000.0, Drone), sp(2400.0, Drone), sp(2800.0, Drone), sp(3200.0, Drone), sp(3600.0, Drone),
            sp(1000.0, Kamikaze), sp(2000.0, Kamikaze), sp(3000.0, Kamikaze), sp(3900.0, Kamikaze),
            sp(1500.0, Bomber), sp(2700.0, Bomber), sp(3500.0, Bomber), sp(800.0, Thug), sp(1900.0, Thug), sp(3100.0, Thug),
        ],
        crates: vec![
            cr(300.0, Drop::Weapon(Famas)), cr(650.0, Drop::Health), cr(1100.0, Drop::Weapon(Intervention)), cr(1500.0, Drop::Speed), cr(1950.0, Drop::Shield),
            cr(2400.0, Drop::Weapon(Striker)), cr(2800.0, Drop::Weapon(Rpg)), cr(3250.0, Drop::Weapon(Flamethrower)), cr(3600.0, Drop::Weapon(Acr)), cr(3650.0, Drop::Health),
            cr(3700.0, Drop::Weapon(Ump)), cr(3750.0, Drop::Weapon(Ak)), cr(3800.0, Drop::Weapon(Tar)),
        ],
        barrels: vec![1100.0, 2600.0],
        checkpoints: vec![1200.0, 2400.0, 3500.0],
        tag: (1068.0, 84.0),
        boss: BossKind::Warden,
        mechanic: Mechanic::LowGravity,
        music: MusicId::L9,
        boss_music: MusicId::Boss,
        gravity: 675.0,
        vehicles: false,
    });

    // ---------------- LEVEL 10: TORRE DEL SINDICATO ----------------
    v.push(LevelDef {
        index: 9,
        name: "TORRE DEL SINDICATO",
        subtitle: "COMBATE DEFINITIVO",
        intro: "LA TORRE DEL SINDICATO. EL REY DEL ASFALTO TE ESPERA: TRES FASES, UNA SOLA SALIDA.",
        theme: ThemeId::Fortress,
        width: 4600.0,
        seed: 103,
        grounds: vec![(0.0, 4600.0)],
        platforms: vec![p1(420.0, 160.0, 110.0), p1(900.0, 130.0, 90.0), p1(1300.0, 160.0, 110.0), p1(1750.0, 130.0, 90.0), p1(2200.0, 160.0, 110.0), p1(2500.0, 120.0, 80.0), p1(2900.0, 160.0, 110.0), p1(3350.0, 130.0, 90.0), p1(3800.0, 160.0, 100.0)],
        hazards: vec![
            hz(800.0, 214.0, 48.0, 10.0, HazardKind::Spike), hz(2000.0, 214.0, 64.0, 10.0, HazardKind::Spike), hz(3100.0, 214.0, 48.0, 10.0, HazardKind::Spike),
            hz(1500.0, 140.0, 8.0, 84.0, HazardKind::Laser(0.4)), hz(2600.0, 140.0, 8.0, 84.0, HazardKind::Laser(2.0)), hz(3600.0, 150.0, 8.0, 74.0, HazardKind::Laser(3.4)),
        ],
        spawns: vec![
            sp(520.0, Thug), sp(1000.0, Thug), sp(1500.0, Thug), sp(2100.0, Thug), sp(2700.0, Thug), sp(3200.0, Thug), sp(3700.0, Thug),
            sp(650.0, Gunner), sp(1200.0, Gunner), sp(1800.0, Gunner), sp(2400.0, Gunner), sp(3000.0, Gunner), sp(3500.0, Gunner), sp(4000.0, Gunner),
            sp(850.0, Brute), sp(1650.0, Brute), sp(2550.0, Brute), sp(3450.0, Brute),
            sp(1100.0, Mutant), sp(2300.0, Mutant), sp(3300.0, Mutant), sp(3900.0, Mutant),
            sp(1400.0, Bomber), sp(2600.0, Bomber), sp(3600.0, Bomber), sp(1600.0, Drone), sp(2200.0, Drone), sp(3100.0, Drone), sp(3800.0, Drone),
            sp(1900.0, Kamikaze), sp(2850.0, Kamikaze), sp(3750.0, Kamikaze),
            spy(470.0, 160.0, Turret), spy(2250.0, 160.0, Turret), spy(2950.0, 160.0, Turret),
        ],
        crates: vec![
            cr(300.0, Drop::Weapon(Acr)), cr(600.0, Drop::Health), cr(1000.0, Drop::Weapon(Famas)), cr(1400.0, Drop::Weapon(Intervention)), cr(1850.0, Drop::Speed),
            cr(2150.0, Drop::Shield), cr(2500.0, Drop::Weapon(Striker)), cr(2850.0, Drop::Weapon(Flamethrower)), cr(3300.0, Drop::Weapon(Rpg)), cr(3900.0, Drop::Health), cr(3950.0, Drop::Weapon(Famas)),
            cr(4050.0, Drop::Weapon(M4)), cr(4100.0, Drop::Weapon(Wa2000)), cr(4150.0, Drop::Weapon(Aa12)), cr(4200.0, Drop::Weapon(Minimi)), cr(4250.0, Drop::Weapon(Barrett)),
        ],
        barrels: vec![1200.0, 2800.0],
        checkpoints: vec![1300.0, 2600.0, 3700.0],
        tag: (2518.0, 104.0),
        boss: BossKind::Kingpin,
        mechanic: Mechanic::None,
        music: MusicId::L10,
        boss_music: MusicId::BossFinal,
        gravity: 1500.0,
        vehicles: false,
    });

    // ---------------- LEVEL 11 (SECRETO): GENTLE HQ ----------------
    v.push(LevelDef {
        index: 10,
        name: "GENTLE HQ",
        subtitle: "REFUGIO DE LA RESISTENCIA",
        intro: "GENTLE HQ: EL REFUGIO DE LA RESISTENCIA EN LA AZOTEA DE LA TORRE. DERROTA AL GUARDIAN Y LLEVATE LA ROSA.",
        theme: ThemeId::Tower,
        width: 3600.0,
        seed: 211,
        grounds: vec![(0.0, 3600.0)],
        platforms: vec![p1(420.0, 160.0, 110.0), p1(820.0, 130.0, 90.0), p1(1250.0, 160.0, 110.0), p1(1700.0, 130.0, 90.0), p1(2150.0, 160.0, 110.0), p1(2600.0, 130.0, 90.0)],
        hazards: vec![hz(1000.0, 150.0, 8.0, 74.0, HazardKind::Laser(0.0)), hz(2000.0, 150.0, 8.0, 74.0, HazardKind::Laser(1.6))],
        spawns: vec![sp(500.0, Drone), sp(600.0, Gunner), sp(900.0, Mutant), sp(1100.0, Kamikaze), sp(1400.0, Gunner), sp(1500.0, Drone), sp(1800.0, Mutant), sp(1900.0, Bomber), sp(2300.0, Gunner), sp(2400.0, Drone), sp(2700.0, Brute), sp(2850.0, Mutant), sp(2950.0, Kamikaze)],
        crates: vec![cr(300.0, Drop::Weapon(Intervention)), cr(700.0, Drop::Health), cr(1300.0, Drop::Weapon(Flamethrower)), cr(1650.0, Drop::Shield), cr(2100.0, Drop::Weapon(Rpg)), cr(2550.0, Drop::Speed), cr(2900.0, Drop::Weapon(Famas)), cr(2950.0, Drop::Health), cr(2990.0, Drop::Weapon(Ak)), cr(3030.0, Drop::Weapon(Minimi)), cr(3070.0, Drop::Weapon(Barrett))],
        barrels: vec![900.0, 2300.0],
        checkpoints: vec![1100.0, 2200.0],
        tag: (2168.0, 144.0),
        boss: BossKind::Warden,
        mechanic: Mechanic::None,
        music: MusicId::L9,
        boss_music: MusicId::BossFinal,
        gravity: 1500.0,
        vehicles: false,
    });

    v
}

// ============================================================ ACHIEVEMENTS
pub struct AchievementDef {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
}

pub const ACHIEVEMENTS: [AchievementDef; 10] = [
    AchievementDef { id: "first_blood", name: "PRIMER GOLPE", desc: "DERROTA A TU PRIMER ENEMIGO." },
    AchievementDef { id: "cleaner", name: "LIMPIADOR DEL BRONX", desc: "COMPLETA EL NIVEL 1." },
    AchievementDef { id: "arsenal", name: "ARSENAL MW2", desc: "USA LAS 5 CATEGORIAS DE ARMAS EN UNA PARTIDA." },
    AchievementDef { id: "untouchable", name: "SIN RASGUNOS", desc: "COMPLETA UN NIVEL SIN RECIBIR DANO." },
    AchievementDef { id: "boss_slayer", name: "CAZADOR DE JEFES", desc: "DERROTA A TU PRIMER JEFE." },
    AchievementDef { id: "tag_hunter", name: "ARTISTA URBANO", desc: "ENCUENTRA LOS 10 GRAFITIS SECRETOS GENTLE." },
    AchievementDef { id: "kingpin", name: "REY DEL BARRIO", desc: "COMPLETA EL JUEGO." },
    AchievementDef { id: "high_roller", name: "MILLONARIO DEL ASFALTO", desc: "CONSIGUE 100.000 PUNTOS." },
    AchievementDef { id: "konami", name: "MODO GENTLEMAN", desc: "ACTIVA EL CODIGO KONAMI." },
    AchievementDef { id: "coop", name: "DUPLA DINAMICA", desc: "COMPLETA UN NIVEL EN COOPERATIVO." },
];

// ============================================================ TEXT HELPERS
pub const STORY_TEXT: &str = "LA CIUDAD: NUEVA YORK VIVE DE LA CALLE: GRAFITIS, TALLERES, MUSICA Y CODIGO ABIERTO. HASTA QUE EL SINDICATO DEL ASFALTO EMPEZO A COMPRAR MANZANAS Y COBRAR PEAJE.\nEL SINDICATO: CONTROLA EL SUBWAY, COMPRO LA COMISARIA, LLENO EL PUERTO Y LEVANTO SU TORRE. SU JEFE, EL REY DEL ASFALTO, QUIERE UNA CIUDAD SIN CALLE: SIN GRAFITIS, SIN VECINOS, SIN RESISTENCIA.\nLA RESISTENCIA GENTLE: EL NOMBRE VIENE DE LOS GENTLE, UN CREW DE GRAFITEROS QUE MARCABA LAS PAREDES PARA SEÑALAR REFUGIOS. HOY ES UNA RED DE VECINOS, ARTISTAS Y PROGRAMADORES. SU FUNDADOR, EL GENTLEMAN, DESAPARECIO CUANDO EL SINDICATO TOMO LA TORRE; SU LEMA: CODIGO LIMPIO, CALLE LIMPIA.\nLOS TRES CAPOS: EL BUSCADOR, EL CORE Y EL VERDE SON CAPOS DE LA TECNOLOGIA DEL BARRIO. EL SINDICATO LES CORTO LAS BUSQUEDAS, LOS DISPOSITIVOS Y LAS GRAFICAS. SALEN A RECUPERARLOS Y A ROMPER EL ASFALTO.\nLAS MARCAS GENTLE: HAY UNA ESCONDIDA EN CADA NIVEL. QUIEN ENCUENTRE LAS 10 DESCUBRE GENTLE HQ, EL REFUGIO DE LA RESISTENCIA.\nTU MISION: CRUZA LOS 10 NIVELES, DERROTA A LOS 10 JEFES Y LLEGA A LA TORRE. LA CALLE CUENTA CON VOS.";

pub const STORY_ENDING: &str = "EL REY DEL ASFALTO CAYO Y LA TORRE SE APAGO. EL SINDICATO SE DESHIZO MANZANA POR MANZANA Y LA CIUDAD VOLVIO A TENER SUS CALLES: GRAFITIS, MUSICA Y CODIGO LIMPIO.
EN GENTLE HQ SE CUELGA UNA ROSA NEON MAS. LOS CAPOS GUARDAN EL TECLADO... HASTA LA PROXIMA JAM.";

pub const LORE_CHARS: [&str; 4] = [
    "EL BUSCADOR (GOOGLE): DUENO DEL BUSCADOR DEL BARRIO. SU SCAR-H DISPARA 4 BALAS DE COLORES EN ABANICO.",
    "EL CORE (APPLE): CUIDA LOS DISPOSITIVOS DEL BARRIO. RECIBE 25% MENOS DANO, INVULNERABILIDAD Y ESCUDOS MAS LARGOS.",
    "EL VERDE (NVIDIA): MANTIENE LAS GRAFICAS DE LOS ARCADES Y TALLERES. BALAS QUE REBOTAN Y +20% DE DANO A JEFES.",
    "EL GENTLEMAN (SECRETO): FUNDADOR DE LA RESISTENCIA GENTLE. POTENCIADORES X2 Y +1 VIDA INICIAL.",
];

pub const STORY_SLIDES: [(&str, &str); 5] = [
    ("1 · LA CIUDAD QUE VENDIERON", "NUEVA YORK VIVIA DE LA CALLE: GRAFITIS, TALLERES, MUSICA Y CODIGO ABIERTO. HASTA QUE EL SINDICATO DEL ASFALTO COMPRO LAS MANZANAS, COBRO PEAJE EN CADA ESQUINA Y SECUESTRO A LOS TRES CAPOS DE LA TECNOLOGIA DEL BARRIO."),
    ("2 · LOS GENTLE", "CUANDO CERRARON LOS LOCALES, UN CREW DE GRAFITEROS LLAMADO LOS GENTLE EMPEZO A MARCAR LAS PAREDES CON UNA PALABRA: GENTLE. ERAN SENALES PARA MARCAR REFUGIOS. HOY ESA RED ES LA RESISTENCIA GENTLE."),
    ("3 · EL GENTLEMAN", "SU FUNDADOR, EL GENTLEMAN, DESAPARECIO CUANDO EL SINDICATO TOMO LA TORRE. ANTES DEJO DIEZ MARCAS GENTLE ESCONDIDAS, UNA POR BARRIO: JUNTAS FORMAN EL MAPA HACIA GENTLE HQ. SU LEMA: CODIGO LIMPIO, CALLE LIMPIA."),
    ("4 · LOS TRES CAPOS", "EL SINDICATO LES CORTO LAS BUSQUEDAS, LOS DISPOSITIVOS Y LAS GRAFICAS. EL BUSCADOR, EL CORE Y EL VERDE SALEN A RECUPERAR LAS DIEZ MARCAS, LIBERAR LOS BARRIOS Y LLEGAR A LA TORRE."),
    ("5 · LA CALLE CUENTA CON VOS", "RECUPERA LA MARCA GENTLE DE CADA BARRIO, DERROTA A LOS 10 JEFES Y LLEGA A GENTLE HQ. ¿COMO TE LLAMAMOS, RESISTENTE?"),
];
