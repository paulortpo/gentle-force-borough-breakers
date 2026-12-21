// NYC graffiti-themed procedural parallax backgrounds, pre-rendered into textures per level.
#![allow(dead_code)]

use macroquad::prelude::*;

use crate::data::*;
use crate::font;
use crate::util::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Prop {
    Lamp, Hydrant, Cab, Trash, Bodega, Steam, Billboard, WaterTower, AcUnit, Antenna,
    Pillar, Bench, Sign, Barrier, PoliceCar, Camera, Railing, Car, Snowman, Lights,
    Container, Barrel, Crane, Forklift, Pipe, Vat, Console, Dish, Banner,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weather {
    None,
    Snow,
    Embers,
    Spores,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Special {
    Street,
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

pub struct NearPal {
    pub wall: [u32; 3],
    pub mortar: u32,
    pub trim: u32,
    pub door: u32,
    pub shutter: u32,
    pub win_frame: u32,
    pub win: u32,
    pub win_lit: u32,
    pub awnings: &'static [u32],
    pub signs: &'static [&'static str],
}

pub struct GroundPal {
    pub style: u8,
    pub sidewalk: u32,
    pub curb: u32,
    pub asphalt: u32,
    pub asphalt2: u32,
    pub line: u32,
}

pub struct Theme {
    pub id: ThemeId,
    pub sky: &'static [u32],
    pub sun: Option<(f32, f32, f32, u32, u32)>,
    pub moon: Option<(f32, f32, f32, u32)>,
    pub stars: bool,
    pub cloud: Option<u32>,
    pub indoor: bool,
    /// body, body2, window, lit chance
    pub far: (u32, u32, u32, f32),
    /// body, dark, window, window lit, lit chance, trim
    pub mid: (u32, u32, u32, u32, f32, u32),
    pub near: NearPal,
    pub ground: GroundPal,
    pub neon: &'static [u32],
    pub graffiti: bool,
    pub props: &'static [Prop],
    /// platform body, top, edge
    pub plat: (u32, u32, u32),
    pub weather: Weather,
    pub lightning: bool,
    pub special: Special,
}

const NEON_A: &[u32] = &[0xFF3D8B, 0xFFD23F, 0x2DE2E6, 0x7DFF6B, 0xFF7A1A, 0xB967FF];
const NEON_B: &[u32] = &[0xFF3D8B, 0x2DE2E6, 0xFFD23F, 0xB967FF, 0x7DFF6B];
const NEON_C: &[u32] = &[0xFF3D5A, 0xFFD23F, 0xB967FF, 0x2DE2E6, 0xFF7A1A];

pub static THEMES: [Theme; 10] = [
    Theme {
        id: ThemeId::Bronx,
        sky: &[0x241446, 0x7A2A62, 0xD9506A, 0xFF9A4A, 0xFFD58A],
        sun: Some((0.74, 0.44, 20.0, 0xFFF3C0, 0xFFB347)),
        moon: None,
        stars: false,
        cloud: Some(0xFF9D7A),
        indoor: false,
        far: (0x5B2A63, 0x4A2152, 0xFFD08A, 0.25),
        mid: (0x7A3352, 0x5E2540, 0x2A1638, 0xFFD166, 0.45, 0xA85A4A),
        near: NearPal {
            wall: [0xA34A3A, 0x8F3D32, 0x7C3229], mortar: 0x5C2822, trim: 0xD9B38C, door: 0x33232B, shutter: 0x5F5F72,
            win_frame: 0xE0C39A, win: 0x1F1630, win_lit: 0xFFCF6B,
            awnings: &[0xC62828, 0x2A7A4A, 0x2A4A9A, 0xC98A1A],
            signs: &["BODEGA 24/7", "PIZZA", "LAVADO", "TACOS", "BARBERIA", "DELI", "GENTLE RAMEN"],
        },
        ground: GroundPal { style: 0, sidewalk: 0x8A8296, curb: 0x5A5468, asphalt: 0x2E2A3A, asphalt2: 0x262232, line: 0xFFD23F },
        neon: NEON_A,
        graffiti: true,
        props: &[Prop::Lamp, Prop::Hydrant, Prop::Cab, Prop::Trash, Prop::Bodega, Prop::Steam],
        plat: (0x8F3D32, 0xE0B070, 0x5C2822),
        weather: Weather::None,
        lightning: false,
        special: Special::Street,
    },
    Theme {
        id: ThemeId::Rooftops,
        sky: &[0x060A24, 0x0E1A44, 0x1C2F6A, 0x3A4A8A],
        sun: None,
        moon: Some((0.78, 0.24, 16.0, 0xF4F1D0)),
        stars: true,
        cloud: Some(0x1C2A5A),
        indoor: false,
        far: (0x131A44, 0x0E1436, 0xFFD98A, 0.35),
        mid: (0x22265A, 0x181C46, 0x0C1030, 0xFFE08A, 0.42, 0x4A4A8A),
        near: NearPal {
            wall: [0x3A3F6E, 0x2E335C, 0x252A4E], mortar: 0x1A1E3C, trim: 0x6A70A8, door: 0x1A1E3C, shutter: 0x3A3F6E,
            win_frame: 0x6A70A8, win: 0x0C1030, win_lit: 0xFFE08A,
            awnings: &[0x3A3F6E],
            signs: &["ROOFTOP", "HOTEL", "24H"],
        },
        ground: GroundPal { style: 1, sidewalk: 0x5A5F8A, curb: 0x3A3F66, asphalt: 0x2E3258, asphalt2: 0x252A4A, line: 0x8A90C8 },
        neon: NEON_B,
        graffiti: true,
        props: &[Prop::Lamp, Prop::Billboard, Prop::WaterTower, Prop::AcUnit, Prop::Antenna],
        plat: (0x3A3F6E, 0x8A90C8, 0x1A1E3C),
        weather: Weather::None,
        lightning: false,
        special: Special::Rooftops,
    },
    Theme {
        id: ThemeId::Subway,
        sky: &[],
        sun: None,
        moon: None,
        stars: false,
        cloud: None,
        indoor: true,
        far: (0x141420, 0x0E0E18, 0xFFD98A, 0.2),
        mid: (0x2A2A3A, 0x1C1C2A, 0x10101C, 0xFFE08A, 0.3, 0x5A5A7A),
        near: NearPal {
            wall: [0xB8B4A4, 0xA6A292, 0x928E80], mortar: 0x6E6A5E, trim: 0x2A6A4A, door: 0x1A1A2A, shutter: 0x4A4A5A,
            win_frame: 0x2A6A4A, win: 0x10101C, win_lit: 0xFFE08A,
            awnings: &[0x2A6A4A],
            signs: &["LINEA G", "SUBWAY", "NO SALIDA"],
        },
        ground: GroundPal { style: 2, sidewalk: 0x8A8676, curb: 0x5A5648, asphalt: 0x3A3A48, asphalt2: 0x2E2E3A, line: 0xFFD23F },
        neon: NEON_A,
        graffiti: true,
        props: &[Prop::Pillar, Prop::Bench, Prop::Sign],
        plat: (0x4A4A5A, 0xC8C8D8, 0x2A2A3A),
        weather: Weather::None,
        lightning: false,
        special: Special::Subway,
    },
    Theme {
        id: ThemeId::Precinct,
        sky: &[0x0A0E2A, 0x16204E, 0x2A2F6E, 0x4A3A6A],
        sun: None,
        moon: Some((0.2, 0.22, 14.0, 0xE8E8FF)),
        stars: true,
        cloud: Some(0x2A2F5E),
        indoor: false,
        far: (0x151B40, 0x101534, 0xFFD98A, 0.3),
        mid: (0x2C335E, 0x1E2446, 0x0E1230, 0xFFCF6B, 0.4, 0x6A70A8),
        near: NearPal {
            wall: [0x3C466E, 0x323B5E, 0x2A3250], mortar: 0x1C2240, trim: 0x9AA4D8, door: 0x1A1E38, shutter: 0x4A5480,
            win_frame: 0x9AA4D8, win: 0x0E1230, win_lit: 0xFFE08A,
            awnings: &[0x1A3A8A, 0x8A1A2A],
            signs: &["PRECINCT 99", "POLICIA", "NO PASAR"],
        },
        ground: GroundPal { style: 0, sidewalk: 0x6A7090, curb: 0x444A68, asphalt: 0x262A40, asphalt2: 0x1E2234, line: 0xE8E8FF },
        neon: &[0xFF3D3D, 0x3D8BFF, 0xFFD23F, 0x2DE2E6, 0xFF3D8B],
        graffiti: true,
        props: &[Prop::Lamp, Prop::Barrier, Prop::PoliceCar, Prop::Camera, Prop::Steam],
        plat: (0x323B5E, 0x9AA4D8, 0x1C2240),
        weather: Weather::None,
        lightning: false,
        special: Special::Precinct,
    },
    Theme {
        id: ThemeId::Bridge,
        sky: &[0x1A1040, 0x4A1A5E, 0xA02A5A, 0xE86A3A, 0xFFB85A],
        sun: Some((0.3, 0.5, 22.0, 0xFFE0A0, 0xFF7A3A)),
        moon: None,
        stars: false,
        cloud: Some(0xE0705A),
        indoor: false,
        far: (0x3A1E52, 0x2C1640, 0xFFD08A, 0.3),
        mid: (0x5A2A5E, 0x441F48, 0x1C1030, 0xFFD166, 0.4, 0x8A4A6A),
        near: NearPal {
            wall: [0x5A5A72, 0x4C4C62, 0x404054], mortar: 0x2A2A3C, trim: 0xB0B0C8, door: 0x22222E, shutter: 0x55556A,
            win_frame: 0xB0B0C8, win: 0x161626, win_lit: 0xFFE08A,
            awnings: &[0xC62828],
            signs: &["PUENTE", "SALIDA 9", "PEAJE"],
        },
        ground: GroundPal { style: 3, sidewalk: 0x6A6A82, curb: 0x48485C, asphalt: 0x2C2C3E, asphalt2: 0x242434, line: 0xFFD23F },
        neon: NEON_A,
        graffiti: true,
        props: &[Prop::Lamp, Prop::Railing, Prop::Car, Prop::Sign, Prop::Steam],
        plat: (0x4C4C62, 0xB0B0C8, 0x2A2A3C),
        weather: Weather::None,
        lightning: false,
        special: Special::Bridge,
    },
    Theme {
        id: ThemeId::Winter,
        sky: &[0x4A5A7A, 0x6A7A9A, 0x9AA8C0, 0xD8E0EC],
        sun: None,
        moon: None,
        stars: false,
        cloud: Some(0xE8EEF8),
        indoor: false,
        far: (0x7A86A0, 0x68748E, 0xFFF0C0, 0.3),
        mid: (0x8A8AA4, 0x6E6E88, 0x3A3A52, 0xFFE08A, 0.45, 0xE8EEF8),
        near: NearPal {
            wall: [0x9A5A4A, 0x8A4E40, 0x7A4438], mortar: 0x5A2E28, trim: 0xE8EEF8, door: 0x33232B, shutter: 0x6A6A80,
            win_frame: 0xE8EEF8, win: 0x2A2A44, win_lit: 0xFFE08A,
            awnings: &[0x2A6A4A, 0xC62828, 0x2A4A9A],
            signs: &["CAFE", "PATINAJE", "TIENDA", "CHOCOLATE"],
        },
        ground: GroundPal { style: 4, sidewalk: 0xC8D4E4, curb: 0x8A9AB0, asphalt: 0x9AACC4, asphalt2: 0x8AA0BC, line: 0xFFFFFF },
        neon: NEON_A,
        graffiti: true,
        props: &[Prop::Lamp, Prop::Hydrant, Prop::Cab, Prop::Snowman, Prop::Lights],
        plat: (0x8AA0C0, 0xF0F6FF, 0x5A7090),
        weather: Weather::Snow,
        lightning: false,
        special: Special::Winter,
    },
    Theme {
        id: ThemeId::Warehouse,
        sky: &[0x0A1020, 0x121C36, 0x1E2C4E],
        sun: None,
        moon: Some((0.84, 0.2, 12.0, 0xE8E8D0)),
        stars: true,
        cloud: Some(0x1A2848),
        indoor: false,
        far: (0x101A32, 0x0C1428, 0xFFD98A, 0.25),
        mid: (0x24304E, 0x1A2440, 0x0C1428, 0xFFD166, 0.35, 0x4A5A8A),
        near: NearPal {
            wall: [0x3A4A5A, 0x324252, 0x2A3848], mortar: 0x1C2630, trim: 0x7A8AA0, door: 0x1A222C, shutter: 0x4A5A6A,
            win_frame: 0x7A8AA0, win: 0x0E1620, win_lit: 0xFFE08A,
            awnings: &[0xB5651D, 0x2A6A4A],
            signs: &["PUERTO 12", "CARGAS", "NO ENTRAR"],
        },
        ground: GroundPal { style: 5, sidewalk: 0x5A6470, curb: 0x3A4450, asphalt: 0x2A323E, asphalt2: 0x222A34, line: 0xFFD23F },
        neon: &[0xFFD23F, 0xFF7A1A, 0x2DE2E6, 0xFF3D8B, 0x7DFF6B],
        graffiti: true,
        props: &[Prop::Container, Prop::Barrel, Prop::Crane, Prop::Lamp, Prop::Forklift],
        plat: (0x4A5A6A, 0xA8B8C8, 0x26303C),
        weather: Weather::None,
        lightning: false,
        special: Special::Warehouse,
    },
    Theme {
        id: ThemeId::Lab,
        sky: &[],
        sun: None,
        moon: None,
        stars: false,
        cloud: None,
        indoor: true,
        far: (0x0A1A14, 0x06120E, 0x7DFF6B, 0.3),
        mid: (0x1A2E26, 0x12221C, 0x08120E, 0x7DFF6B, 0.35, 0x3A6A54),
        near: NearPal {
            wall: [0x2A3E36, 0x22342E, 0x1C2C26], mortar: 0x101C18, trim: 0x5A8A72, door: 0x0E1A16, shutter: 0x2A4A3E,
            win_frame: 0x5A8A72, win: 0x08120E, win_lit: 0x7DFF6B,
            awnings: &[0x1A5A3A],
            signs: &["LAB 8", "BIOHAZARD", "MUTACION"],
        },
        ground: GroundPal { style: 6, sidewalk: 0x3A4E46, curb: 0x24342E, asphalt: 0x1E2C28, asphalt2: 0x182420, line: 0x7DFF6B },
        neon: &[0x7DFF6B, 0xFFD23F, 0x2DE2E6, 0xFF3D8B, 0xB967FF],
        graffiti: true,
        props: &[Prop::Pipe, Prop::Vat, Prop::Console, Prop::Barrel],
        plat: (0x2A4A3E, 0x7DFF9B, 0x10201A),
        weather: Weather::Spores,
        lightning: false,
        special: Special::Lab,
    },
    Theme {
        id: ThemeId::Tower,
        sky: &[0x04061A, 0x0A1236, 0x1C2A6A, 0x5A3A8A, 0xFF6A8A],
        sun: None,
        moon: None,
        stars: true,
        cloud: Some(0x2A2A6A),
        indoor: false,
        far: (0x121A4A, 0x0C1238, 0xFFE08A, 0.3),
        mid: (0x2A2A6A, 0x1C1C50, 0x0A0E30, 0xFFE08A, 0.4, 0x6A6AB8),
        near: NearPal {
            wall: [0x3A3A7A, 0x30306A, 0x28285A], mortar: 0x16163A, trim: 0x9A9AE8, door: 0x12123A, shutter: 0x4A4A8A,
            win_frame: 0x9A9AE8, win: 0x0A0E30, win_lit: 0x2DE2E6,
            awnings: &[0x5A2A9A],
            signs: &["TORRE", "ANTENA", "CERO-G"],
        },
        ground: GroundPal { style: 7, sidewalk: 0x5A5A9A, curb: 0x3A3A6A, asphalt: 0x26264E, asphalt2: 0x1E1E42, line: 0x2DE2E6 },
        neon: &[0x2DE2E6, 0xFF3D8B, 0xFFD23F, 0xB967FF, 0x7DFF6B],
        graffiti: true,
        props: &[Prop::Antenna, Prop::Dish, Prop::Lamp, Prop::Console],
        plat: (0x3A3A7A, 0x9A9AE8, 0x16163A),
        weather: Weather::None,
        lightning: false,
        special: Special::Tower,
    },
    Theme {
        id: ThemeId::Fortress,
        sky: &[0x0C0612, 0x1E0A22, 0x3A0E2A, 0x5A1230],
        sun: None,
        moon: Some((0.16, 0.2, 15.0, 0xFF5A5A)),
        stars: false,
        cloud: Some(0x2A1028),
        indoor: false,
        far: (0x1A0A20, 0x120616, 0xFF4A4A, 0.3),
        mid: (0x2A1028, 0x1C0A1C, 0x0E0614, 0xFF4A4A, 0.4, 0x6A2A4A),
        near: NearPal {
            wall: [0x2C1C2E, 0x241624, 0x1C121E], mortar: 0x0E0810, trim: 0x8A3A5A, door: 0x0C0810, shutter: 0x3A2A40,
            win_frame: 0x8A3A5A, win: 0x0E0614, win_lit: 0xFF4A4A,
            awnings: &[0x8A1020],
            signs: &["SINDICATO", "PROHIBIDO", "TORRE"],
        },
        ground: GroundPal { style: 8, sidewalk: 0x3A2A40, curb: 0x241A2A, asphalt: 0x1E1424, asphalt2: 0x180F1C, line: 0xFF3D5A },
        neon: NEON_C,
        graffiti: true,
        props: &[Prop::Lamp, Prop::Banner, Prop::Camera, Prop::Barrier],
        plat: (0x2C1C2E, 0x8A3A5A, 0x0E0810),
        weather: Weather::Embers,
        lightning: true,
        special: Special::Fortress,
    },
];

pub fn theme(id: ThemeId) -> &'static Theme {
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}

const GRAFFITI_WORDS: [&str; 16] = [
    "GENTLE", "NYC", "ALAN", "FORCE", "BRONX", "REBEL", "JAM", "KINGS", "WILD", "RUSH", "CODE", "BOROUGH", "ASFALTO", "CREW", "WAVE", "ZERO",
];

// ============================================================ IMAGE BUFFER
pub struct ImgBuf {
    pub w: i32,
    pub h: i32,
    pub data: Vec<u8>,
}

impl ImgBuf {
    pub fn new(w: i32, h: i32) -> Self {
        ImgBuf { w, h, data: vec![0; (w * h * 4) as usize] }
    }

    #[inline]
    pub fn px(&mut self, x: i32, y: i32, c: Color) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        if c.a >= 0.999 {
            self.data[i] = (c.r * 255.0) as u8;
            self.data[i + 1] = (c.g * 255.0) as u8;
            self.data[i + 2] = (c.b * 255.0) as u8;
            self.data[i + 3] = 255;
        } else {
            let a = c.a;
            let ia = 1.0 - a;
            self.data[i] = ((c.r * a + self.data[i] as f32 / 255.0 * ia) * 255.0) as u8;
            self.data[i + 1] = ((c.g * a + self.data[i + 1] as f32 / 255.0 * ia) * 255.0) as u8;
            self.data[i + 2] = ((c.b * a + self.data[i + 2] as f32 / 255.0 * ia) * 255.0) as u8;
            self.data[i + 3] = 255;
        }
    }

    pub fn r(&mut self, x: i32, y: i32, w: i32, h: i32, hex: u32) {
        let c = rgb(hex);
        for yy in y..y + h {
            for xx in x..x + w {
                self.px(xx, yy, c);
            }
        }
    }

    pub fn ra(&mut self, x: i32, y: i32, w: i32, h: i32, hex: u32, a: f32) {
        let c = rgba(hex, a);
        for yy in y..y + h {
            for xx in x..x + w {
                self.px(xx, yy, c);
            }
        }
    }

    pub fn circle(&mut self, cx: i32, cy: i32, r: i32, hex: u32, a: f32) {
        let c = rgba(hex, a);
        for yy in (cy - r)..=(cy + r) {
            for xx in (cx - r)..=(cx + r) {
                let dx = xx - cx;
                let dy = yy - cy;
                if dx * dx + dy * dy <= r * r {
                    self.px(xx, yy, c);
                }
            }
        }
    }

    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, hex: u32) {
        let c = rgb(hex);
        let n = ((x1 - x0).abs().max((y1 - y0).abs())).ceil().max(1.0) as i32;
        let t = thick.max(1.0);
        for i in 0..=n {
            let tt = i as f32 / n as f32;
            let x = lerpf(x0, x1, tt).round() as i32;
            let y = lerpf(y0, y1, tt).round() as i32;
            self.r(x, y, t as i32, t as i32, hex);
            let _ = c;
        }
    }

    pub fn raw_text(&mut self, s: &str, x: i32, y: i32, hex: u32, scale: i32) {
        let mut cx = x;
        for ch in s.chars() {
            if ch == ' ' {
                cx += 4 * scale;
                continue;
            }
            if let Some(g) = font::glyph(ch) {
                for (r, row) in g.split('/').enumerate() {
                    for (c, b) in row.bytes().enumerate() {
                        if b == b'#' {
                            self.r(cx + c as i32 * scale, y + r as i32 * scale, scale, scale, hex);
                        }
                    }
                }
            }
            cx += 6 * scale;
        }
    }

    pub fn graffiti_word(&mut self, x: i32, y: i32, word: &str, pal: [u32; 3], scale: i32, rnd: &mut Rng) {
        let dark = 0x12081E;
        let w = word.len() as i32 * 6 * scale;
        for (i, _) in word.chars().enumerate() {
            let cx = x + i as i32 * 6 * scale + 3 * scale;
            let cy = y + 4 * scale;
            self.circle(cx, cy, (6.5 * scale as f32) as i32, 0x1C1030, 0.32);
        }
        for (i, ch) in word.chars().enumerate() {
            let cx = x + i as i32 * 6 * scale;
            let cy = y + if i % 2 == 1 { scale } else { 0 };
            let s = ch.to_string();
            for ox in -1..=1 {
                for oy in -1..=1 {
                    if ox != 0 || oy != 0 {
                        self.raw_text(&s, cx + ox * scale, cy + oy * scale, dark, scale);
                    }
                }
            }
        }
        for (i, ch) in word.chars().enumerate() {
            let cx = x + i as i32 * 6 * scale;
            let cy = y + if i % 2 == 1 { scale } else { 0 };
            let s = ch.to_string();
            self.raw_text(&s, cx, cy, pal[i % 2], scale);
            self.r(cx + scale, cy + scale, scale, scale, 0xFFFFFF);
            if scale >= 3 {
                self.r(cx + 2 * scale, cy + scale, scale, scale, 0xFFFFFF);
            }
        }
        // underline swoosh
        self.line(x as f32 - scale as f32, y as f32 + 8.6 * scale as f32, x as f32 + w as f32 + scale as f32, y as f32 + 7.6 * scale as f32, (scale as f32 * 0.7).max(1.0), pal[2]);
        // drips
        for _ in 0..3 {
            let dx = x + (rnd.next() * w as f32) as i32;
            let dy = y + 8 * scale;
            let dh = 2 + (rnd.next() * 5.0) as i32;
            self.r(dx, dy, (scale as f32 * 0.6).max(1.0) as i32, dh, pal[0]);
        }
    }

    pub fn tag(&mut self, x: i32, y: i32, w: i32, h: i32, hex: u32, rnd: &mut Rng) {
        let mut px = x as f32;
        let mut py = y as f32 + h as f32 * 0.5;
        let n = 5 + rnd.pick(5);
        for _ in 0..n {
            let nx = px + w as f32 / n as f32;
            let ny = y as f32 + rnd.next() * h as f32;
            self.line(px, py, nx, ny, 1.0, hex);
            px = nx;
            py = ny;
        }
        if rnd.chance(0.5) {
            let cx = x + (rnd.next() * w as f32) as i32;
            let cy = y + (rnd.next() * h as f32) as i32;
            let r = 2 + rnd.pick(2) as i32;
            self.line((cx - r) as f32, cy as f32, (cx + r) as f32, cy as f32, 1.0, hex);
            self.line(cx as f32, (cy - r) as f32, cx as f32, (cy + r) as f32, 1.0, hex);
        }
    }

    pub fn brick_wall(&mut self, x: i32, y: i32, w: i32, h: i32, cols: [u32; 3], mortar: u32, rnd: &mut Rng) {
        self.r(x, y, w, h, cols[0]);
        self.r(x, y + (h as f32 * 0.55) as i32, w, (h as f32 * 0.45) as i32, cols[1]);
        let mut row = 0;
        let mut ry = y;
        while ry < y + h {
            self.r(x, ry, w, 1, mortar);
            let off = (row % 2) * 7;
            let mut bx = x + off;
            while bx < x + w {
                self.r(bx, ry, 1, 6, mortar);
                bx += 14;
            }
            row += 1;
            ry += 6;
        }
        let n = (w * h / 260) as usize;
        for _ in 0..n {
            let bx = x + rnd.pick((w / 14).max(1) as usize) as i32 * 14 + if rnd.chance(0.5) { 7 } else { 0 };
            let by = y + rnd.pick((h / 6).max(1) as usize) as i32 * 6;
            let c = if rnd.chance(0.5) { rgba(0x000000, 0.18) } else { rgba(0xFFFFFF, 0.07) };
            for yy in by + 1..by + 6 {
                for xx in bx + 1..bx + 14 {
                    self.px(xx, yy, c);
                }
            }
        }
    }

    pub fn window(&mut self, x: i32, y: i32, w: i32, h: i32, lit: bool, frame: u32, glass: u32, glass_lit: u32, sill: u32) {
        self.r(x - 2, y - 2, w + 4, h + 4, frame);
        self.r(x, y, w, h, if lit { glass_lit } else { glass });
        self.r(x + w / 2 - 1, y, 2, h, frame);
        self.r(x, y + h / 2 - 1, w, 2, frame);
        if lit {
            self.ra(x, y, w, (h as f32 * 0.35) as i32, 0x000000, 0.22);
        }
        self.ra(x + 2, y + 2, (w / 4).max(2), 2, 0xFFFFFF, 0.16);
        self.r(x - 3, y + h + 2, w + 6, 2, sill);
    }

    pub fn fire_escape(&mut self, x: i32, y: i32, _rnd: &mut Rng) {
        let mut fy = y;
        while fy < y + 86 {
            self.r(x, fy, 42, 2, 0x1C1C2A);
            let mut bx = x;
            while bx <= x + 42 {
                self.r(bx, fy - 8, 1, 8, 0x1C1C2A);
                bx += 7;
            }
            self.r(x, fy - 9, 42, 1, 0x1C1C2A);
            self.r(x + 20, fy, 2, 28, 0x1C1C2A);
            self.r(x + 30, fy, 2, 28, 0x1C1C2A);
            fy += 28;
        }
    }

    pub fn to_texture(&self) -> Texture2D {
        let t = Texture2D::from_rgba8(self.w as u16, self.h as u16, &self.data);
        t.set_filter(FilterMode::Nearest);
        t
    }
}

// ============================================================ ANIMATED PROPS
#[derive(Clone, Copy)]
pub struct AnimProp {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: u32,
    pub phase: f32,
    pub kind: u8, // 0 lamp, 1 billboard, 2 steam, 3 police, 4 bubbles, 5 panel, 6 dot
}

fn push_anim(v: &mut Vec<AnimProp>, x: f32, y: f32, color: u32, phase: f32, kind: u8) {
    v.push(AnimProp { x, y, w: 0.0, h: 0.0, color, phase, kind });
}

// ============================================================ LAYER BUILDERS
fn make_far(th: &Theme, seed: u32) -> ImgBuf {
    let mut rnd = Rng::new(seed);
    let mut b = ImgBuf::new(960, 270);
    if th.indoor {
        b.r(0, 0, 960, 270, th.far.1);
        match th.special {
            Special::Subway => {
                let mut x = 0;
                while x < 960 {
                    b.r(x + 20, 70, 80, 154, 0x0C0C16);
                    b.circle(x + 60, 70, 40, 0x0C0C16, 1.0);
                    b.r(x + 30, 120, 60, 3, 0x181826);
                    b.r(x + 40, 140, 40, 3, 0x181826);
                    b.ra(x + 50, 60, 20, 4, 0xFFD278, 0.25);
                    x += 120;
                }
                b.r(0, 0, 960, 24, 0x1C1C2A);
            }
            Special::Lab => {
                let mut x = 0;
                while x < 960 {
                    b.r(x + 10, 40, 140, 184, 0x0C1C16);
                    b.ra(x + 30, 80, 100, 8, 0x7DFF6B, 0.12);
                    b.circle(x + 80, 150, 46, 0x12281E, 1.0);
                    for k in 0..8 {
                        let a = k as f32 * std::f32::consts::TAU / 8.0;
                        b.circle(x + 80 + (a.cos() * 46.0) as i32, 150 + (a.sin() * 46.0) as i32, 2, 0x2A5A44, 1.0);
                    }
                    x += 160;
                }
            }
            _ => {
                let mut x = 0;
                while x < 960 {
                    b.r(x, 60, 60, 164, 0x0C1424);
                    b.r(x + 70, 90, 120, 134, 0x18243C);
                    b.r(x + 80, 100, 100, 6, 0x2A3A58);
                    x += 200;
                }
            }
        }
        return b;
    }
    if th.special == Special::Tower {
        return b;
    }
    // skyline silhouettes
    let mut x = -10;
    while x < 960 {
        let w = 26 + rnd.pick(44) as i32;
        let h = 46 + rnd.pick(86) as i32;
        let top = GY as i32 - h;
        let col = if rnd.chance(0.5) { th.far.0 } else { th.far.1 };
        b.r(x, top, w, h, col);
        if rnd.chance(0.35) {
            b.r(x + (w as f32 * 0.3) as i32, top - 14, 2, 14, col);
        }
        if rnd.chance(0.25) {
            b.r(x + 4, top - 6, w - 8, 6, col);
        }
        let mut wy = top + 6;
        while wy < GY as i32 - 8 {
            let mut wx = x + 4;
            while wx < x + w - 5 {
                if rnd.chance(th.far.3) {
                    b.r(wx, wy, 3, 4, th.far.2);
                }
                wx += 7;
            }
            wy += 9;
        }
        x += w + if rnd.chance(0.3) { 0 } else { 2 + rnd.pick(8) as i32 };
    }
    b
}

fn make_mid(th: &Theme, seed: u32, anim: &mut Vec<AnimProp>) -> ImgBuf {
    let mut rnd = Rng::new(seed);
    let mut b = ImgBuf::new(1280, 270);
    match th.special {
        Special::Subway => {
            b.r(0, 0, 1280, 270, 0x1E1E2E);
            b.r(0, 40, 1280, 120, 0x2A2A3E);
            let mut x = 0;
            while x < 1280 {
                b.r(x, 40, 1, 120, 0x3A3A54);
                x += 16;
            }
            let mut y = 40;
            while y < 160 {
                b.r(0, y, 1280, 1, 0x3A3A54);
                y += 16;
            }
            let mut x = 60;
            while x < 1280 {
                b.r(x, 62, 150, 26, 0x0E0E18);
                b.r(x, 62, 150, 4, 0x2A6A4A);
                b.raw_text("SUBWAY LINEA G", x + 10, 72, 0xE8E8D8, 1);
                push_anim(anim, (x + 140) as f32, 70.0, 0xFFD23F, rnd.range(0.0, 6.0), 6);
                x += 320;
            }
            let mut x = 240;
            while x < 1280 {
                b.r(x, 110, 40, 44, 0x3A3A52);
                b.r(x + 4, 114, 32, 8, 0xFF3D8B);
                b.r(x + 4, 128, 32, 4, 0x2DE2E6);
                b.r(x + 4, 136, 22, 4, 0x2DE2E6);
                x += 320;
            }
            b.r(0, 160, 1280, 64, 0x141420);
            return b;
        }
        Special::Lab => {
            b.r(0, 0, 1280, 270, 0x14261F);
            let mut x = 0;
            while x < 1280 {
                b.r(x, 30, 140, 194, 0x0E1C16);
                b.r(x + 10, 50, 120, 10, 0x2A5A44);
                b.ra(x + 34, 80, 72, 110, 0x7DFF6B, 0.25);
                b.ra(x + 34, 130, 72, 60, 0x7DFF6B, 0.5);
                b.r(x + 30, 76, 80, 6, 0x3A6A54);
                b.r(x + 30, 188, 80, 6, 0x3A6A54);
                b.r(x + 40, 70, 6, 6, 0x0A1410);
                b.r(x + 94, 70, 6, 6, 0x0A1410);
                push_anim(anim, (x + 60) as f32, 120.0, 0x7DFF6B, rnd.range(0.0, 6.0), 6);
                x += 180;
            }
            return b;
        }
        Special::Warehouse => {
            b.r(0, 0, 1280, 270, 0x16203A);
            let mut x = 0;
            while x < 1280 {
                b.r(x, 50, 160, 174, 0x101A30);
                b.r(x + 10, 60, 140, 8, 0x24304E);
                b.r(x + 30, 110, 100, 114, 0x0C1428);
                let mut sy = 120;
                while sy < 220 {
                    b.r(x + 30, sy, 100, 2, 0x24304E);
                    sy += 12;
                }
                push_anim(anim, (x + 70) as f32, 72.0, 0xFFD23F, rnd.range(0.0, 6.0), 6);
                x += 220;
            }
            return b;
        }
        Special::Bridge => {
            b.ra(0, 190, 1280, 40, 0x0A0A28, 0.55);
            let mut tx = 140;
            while tx < 1280 {
                b.r(tx, 40, 26, 184, 0x3A2A4A);
                b.r(tx + 80, 40, 26, 184, 0x3A2A4A);
                b.r(tx, 70, 106, 10, 0x3A2A4A);
                b.r(tx, 120, 106, 8, 0x3A2A4A);
                b.r(tx, 40, 106, 6, 0x3A2A4A);
                // cables
                let mut i = 0;
                while i <= 20 {
                    let tt = i as f32 / 20.0;
                    let cx = lerpf(tx as f32 + 13.0, tx as f32 - 200.0, tt);
                    let cy = lerpf(44.0, 150.0, tt) - (tt * (1.0 - tt) * 4.0 * 60.0);
                    b.circle(cx as i32, cy as i32, 1, 0x4A3A5A, 1.0);
                    i += 1;
                }
                let mut i = 0;
                while i <= 20 {
                    let tt = i as f32 / 20.0;
                    let cx = lerpf(tx as f32 + 93.0, tx as f32 + 330.0, tt);
                    let cy = lerpf(44.0, 150.0, tt) - (tt * (1.0 - tt) * 4.0 * 70.0);
                    b.circle(cx as i32, cy as i32, 1, 0x4A3A5A, 1.0);
                    i += 1;
                }
                push_anim(anim, (tx + 12) as f32, 36.0, 0xFF4A4A, rnd.range(0.0, 6.0), 6);
                tx += 520;
            }
            return b;
        }
        _ => {}
    }
    // generic city mid layer
    let mut x = -20;
    while x < 1280 {
        let w = 70 + rnd.pick(70) as i32;
        let h = 90 + rnd.pick(90) as i32;
        let top = GY as i32 - h;
        let col = if rnd.chance(0.5) { th.mid.0 } else { th.mid.1 };
        b.r(x, top, w, h, col);
        b.ra(x + w - 8, top, 8, h, 0x000000, 0.22);
        b.r(x, top, w, 4, th.mid.5);
        let mut wy = top + 12;
        while wy < GY as i32 - 16 {
            let mut wx = x + 8;
            while wx < x + w - 10 {
                let lit = rnd.chance(th.mid.4);
                b.r(wx, wy, 6, 8, if lit { th.mid.3 } else { th.mid.2 });
                wx += 12;
            }
            wy += 14;
        }
        let r = rnd.next();
        if r < 0.25 {
            b.r(x + 14, top - 20, 22, 14, th.mid.1);
            b.r(x + 16, top - 6, 2, 6, th.mid.1);
            b.r(x + 32, top - 6, 2, 6, th.mid.1);
            b.r(x + 14, top - 22, 22, 3, th.mid.5);
        } else if r < 0.5 {
            let bw = 56;
            let bh = 22;
            let bx = x + 6;
            let by = top - bh - 8;
            b.r(bx, by, bw, bh, 0x14142A);
            b.r(bx + 8, by + bh, 3, 8, 0x14142A);
            b.r(bx + bw - 11, by + bh, 3, 8, 0x14142A);
            let nc = th.neon[rnd.pick(th.neon.len())];
            b.r(bx + 4, by + 4, bw - 8, 3, nc);
            let labels = ["GENTLE", "NYC", "JAM", "ALAN", "24H", "CODE"];
            b.raw_text(labels[rnd.pick(6)], bx + 5, by + 10, nc, 1);
            anim.push(AnimProp { x: bx as f32, y: by as f32, w: bw as f32, h: bh as f32, color: nc, phase: rnd.range(0.0, 6.0), kind: 1 });
        } else if r < 0.62 {
            b.r(x + w / 2 - 1, top - 18, 2, 18, th.mid.1);
            b.r(x + w / 2 - 2, top - 20, 4, 3, 0xFF3D3D);
            push_anim(anim, (x + w / 2 - 2) as f32, (top - 20) as f32, 0xFF3D3D, rnd.range(0.0, 6.0), 6);
        }
        if th.id == ThemeId::Winter {
            b.r(x, top - 2, w, 4, 0xF0F6FF);
        }
        if th.id == ThemeId::Fortress {
            b.ra(x + 4, top + 6, 2, h - 12, 0xFF3D5A, 0.5);
        }
        x += w + 2 + rnd.pick(10) as i32;
    }
    b
}

fn pick_graffiti(rnd: &mut Rng) -> &'static str {
    GRAFFITI_WORDS[rnd.pick(GRAFFITI_WORDS.len())]
}

fn pal_from(th: &Theme, rnd: &mut Rng) -> [u32; 3] {
    let n = th.neon.len();
    [th.neon[rnd.pick(n)], th.neon[rnd.pick(n)], th.neon[rnd.pick(n)]]
}

fn make_near(th: &Theme, seed: u32, anim: &mut Vec<AnimProp>) -> ImgBuf {
    let mut rnd = Rng::new(seed);
    let mut b = ImgBuf::new(1600, 270);
    let gy = GY as i32;

    match th.special {
        Special::Rooftops => {
            let mut x = 0;
            while x < 1600 {
                if rnd.chance(0.5) {
                    let wx = x + 40 + rnd.pick(100) as i32;
                    b.r(wx, 140, 46, 40, 0x2A2F58);
                    b.r(wx, 136, 46, 6, 0x3A3F6E);
                    b.r(wx + 6, 180, 4, 44, 0x1A1E3C);
                    b.r(wx + 36, 180, 4, 44, 0x1A1E3C);
                    b.r(wx + 8, 190, 30, 2, 0x1A1E3C);
                    b.r(wx + 8, 206, 30, 2, 0x1A1E3C);
                    let pal = pal_from(th, &mut rnd);
                    b.graffiti_word(wx + 4, 150, "NYC", pal, 2, &mut rnd);
                }
                let bx = x + 120 + rnd.pick(60) as i32;
                if rnd.chance(0.6) {
                    b.r(bx, 168, 36, 28, 0x22265A);
                    b.r(bx + 4, 172, 28, 8, 0x14183A);
                    b.r(bx + 6, 184, 24, 2, 0x4A4A8A);
                    b.r(bx + 6, 188, 24, 2, 0x4A4A8A);
                    b.r(bx + 10, 196, 4, 28, 0x6A70A8);
                    b.r(bx + 22, 196, 4, 28, 0x6A70A8);
                }
                x += 220;
            }
            b.brick_wall(0, 210, 1600, 14, th.near.wall, th.near.mortar, &mut rnd);
            for _ in 0..12 {
                let tx = rnd.pick(1560) as i32;
                let ty = 196 + rnd.pick(16) as i32;
                let tw = 30 + rnd.pick(30) as i32;
                let col = th.neon[rnd.pick(th.neon.len())];
                b.tag(tx, ty, tw, 8 + rnd.pick(6) as i32, col, &mut rnd);
            }
            return b;
        }
        Special::Subway => {
            b.r(0, 0, 1600, gy, 0x8A8676);
            let mut x = 0;
            while x < 1600 {
                b.r(x, 0, 1, gy, 0x6E6A5E);
                x += 16;
            }
            let mut y = 0;
            while y < gy {
                b.r(0, y, 1600, 1, 0x6E6A5E);
                y += 16;
            }
            b.r(0, 0, 1600, 10, 0x2A6A4A);
            b.r(0, 116, 1600, 6, 0x2A6A4A);
            let mut x = 40;
            while x < 1600 {
                let pal = pal_from(th, &mut rnd);
                let word = pick_graffiti(&mut rnd);
                b.graffiti_word(x, 62 + rnd.pick(14) as i32, word, pal, 3, &mut rnd);
                let col = th.neon[rnd.pick(th.neon.len())];
                b.tag(x + 20, 130 + rnd.pick(30) as i32, 40 + rnd.pick(30) as i32, 12, col, &mut rnd);
                x += 250;
            }
            let mut x = 90;
            while x < 1600 {
                b.brick_wall(x, 0, 30, gy, [0x5A7A6A, 0x4E6C5E, 0x425E52], 0x2A3E36, &mut rnd);
                b.r(x, 0, 30, 14, 0x2A6A4A);
                b.r(x, gy - 16, 30, 16, 0x2A6A4A);
                b.r(x + 6, 40, 18, 24, 0x1A2A24);
                let col = th.neon[rnd.pick(th.neon.len())];
                b.tag(x + 2, 140, 26, 14, col, &mut rnd);
                push_anim(anim, (x + 10) as f32, 46.0, 0xFFD23F, rnd.range(0.0, 6.0), 0);
                x += 260;
            }
            let mut x = 240;
            while x < 1600 {
                b.r(x, 204, 64, 6, 0x3A3A4A);
                b.r(x + 4, 210, 4, 14, 0x3A3A4A);
                b.r(x + 56, 210, 4, 14, 0x3A3A4A);
                b.r(x + 80, 34, 120, 24, 0x0E0E18);
                b.r(x + 80, 34, 120, 4, 0x2A6A4A);
                b.raw_text("ANDEN 3", x + 92, 44, 0xE8E8D8, 1);
                x += 520;
            }
            return b;
        }
        Special::Warehouse => {
            b.r(0, 30, 1600, gy - 30, 0x3A4A5A);
            let mut x = 0;
            while x < 1600 {
                b.ra(x, 30, 2, gy - 30, 0x000000, 0.2);
                x += 10;
            }
            b.r(0, 26, 1600, 6, 0x7A8AA0);
            let ccols: [[u32; 2]; 5] = [[0xB5453A, 0x8A2F28], [0x2F6A8A, 0x1E4A66], [0x3A8A5A, 0x2A6644], [0xC98A2A, 0x9A661A], [0x6A4A9A, 0x4A3272]];
            let mut x = 30;
            while x < 1600 {
                let cc = ccols[rnd.pick(5)];
                let cw = 130;
                let ch = 56;
                let cy = 168;
                b.r(x, cy, cw, ch, cc[1]);
                b.r(x + 3, cy + 3, cw - 6, ch - 6, cc[0]);
                let mut sx = x + 10;
                while sx < x + cw - 6 {
                    b.r(sx, cy + 4, 2, ch - 8, cc[1]);
                    sx += 9;
                }
                let labels = ["PUERTO", "NYC", "CARGA", "GENTLE"];
                b.raw_text(labels[rnd.pick(4)], x + 14, cy + 20, 0xF4F1FF, 1);
                let col = th.neon[rnd.pick(th.neon.len())];
                b.tag(x + 40, cy + 30, 60, 14, col, &mut rnd);
                x += 300;
            }
            for _ in 0..8 {
                let bx = 40 + rnd.pick(1500) as i32;
                b.r(bx, 204, 14, 20, 0x4A5A6A);
                b.r(bx, 206, 14, 2, 0x7A8AA0);
                b.r(bx, 218, 14, 2, 0x7A8AA0);
            }
            return b;
        }
        Special::Lab => {
            b.r(0, 0, 1600, gy, 0x1C2C26);
            b.r(0, 60, 1600, 18, 0x3A6A54);
            b.r(0, 96, 1600, 10, 0x3A6A54);
            let mut x = 20;
            while x < 1600 {
                b.r(x, 58, 8, 22, 0x5A8A72);
                x += 90;
            }
            let mut x = 0;
            while x < 1600 {
                b.r(x + 30, 130, 70, 94, 0x3A6A54);
                b.ra(x + 36, 160, 58, 64, 0x7DFF6B, 0.35);
                b.ra(x + 36, 190, 58, 34, 0x7DFF6B, 0.65);
                b.r(x + 40, 150, 50, 8, 0x0A1410);
                push_anim(anim, (x + 44) as f32, 164.0, 0x7DFF6B, rnd.range(0.0, 6.0), 4);
                b.r(x + 120, 176, 44, 48, 0x2A3E36);
                b.r(x + 125, 182, 34, 20, 0x0E1A16);
                b.r(x + 128, 186, 12, 3, if rnd.chance(0.5) { 0x7DFF6B } else { 0x2DE2E6 });
                b.r(x + 128, 192, 20, 2, 0x7DFF6B);
                let col = th.neon[rnd.pick(th.neon.len())];
                b.tag(x + 118, 150, 48, 14, col, &mut rnd);
                x += 200;
            }
            b.r(0, 214, 1600, 4, 0xFFD23F);
            let mut x = 0;
            while x < 1600 {
                b.r(x, 214, 8, 4, 0x1A1A1A);
                x += 16;
            }
            return b;
        }
        Special::Tower => {
            b.r(0, 70, 1600, gy - 70, 0x2E2E66);
            let mut x = 0;
            while x < 1600 {
                b.r(x, 70, 160, gy - 70, 0x3A3A7A);
                b.r(x, 70, 160, 4, 0x22224E);
                b.r(x + 156, 70, 4, gy - 70, 0x22224E);
                b.ra(x + 14, 88, 54, 36, 0x2DE2E6, 0.25);
                b.ra(x + 18, 92, 30, 4, 0x2DE2E6, 0.7);
                b.ra(x + 18, 100, 44, 2, 0x2DE2E6, 0.7);
                b.ra(x + 18, 106, 20, 2, 0x2DE2E6, 0.7);
                anim.push(AnimProp { x: (x + 14) as f32, y: 88.0, w: 54.0, h: 36.0, color: 0x2DE2E6, phase: rnd.range(0.0, 6.0), kind: 5 });
                if rnd.chance(0.75) {
                    let pal = pal_from(th, &mut rnd);
                    let word = pick_graffiti(&mut rnd);
                    b.graffiti_word(x + 14 + rnd.pick(20) as i32, 148, word, pal, 2, &mut rnd);
                }
                b.r(x + 130, 34, 4, 36, 0x4A4A8A);
                b.r(x + 128, 30, 8, 5, 0xFF3D5A);
                x += 180;
            }
            return b;
        }
        Special::Fortress => {
            b.brick_wall(0, 20, 1600, gy - 20, th.near.wall, th.near.mortar, &mut rnd);
            let mut x = 0;
            while x < 1600 {
                b.ra(x + 12, 40, 12, gy - 70, 0xFF3D5A, 0.3);
                b.r(x + 16, 40, 4, gy - 70, 0xFF3D5A);
                b.r(x + 44, 46, 36, 70, 0x8A1020);
                b.r(x + 52, 56, 20, 4, 0xFFD23F);
                b.r(x + 60, 62, 4, 30, 0xFFD23F);
                b.r(x + 52, 74, 20, 4, 0xFFD23F);
                if rnd.chance(0.85) {
                    let pal = pal_from(th, &mut rnd);
                    let word = pick_graffiti(&mut rnd);
                    b.graffiti_word(x + 96 + rnd.pick(20) as i32, 140 + rnd.pick(20) as i32, word, pal, 3, &mut rnd);
                }
                b.r(x + 168, 70, 14, 8, 0x5A5A70);
                b.r(x + 176, 73, 3, 3, 0xFF3D3D);
                push_anim(anim, (x + 178) as f32, 74.0, 0xFF3D3D, rnd.range(0.0, 6.0), 6);
                x += 200;
            }
            return b;
        }
        Special::Bridge => {
            b.r(0, 190, 1600, 6, 0x3A3A52);
            let mut x = 0;
            while x < 1600 {
                b.r(x, 180, 6, 44, 0x5A5A7A);
                x += 46;
            }
            b.r(0, 180, 1600, 3, 0x6A6A8A);
            b.r(0, 198, 1600, 2, 0x6A6A8A);
            let mut x = 60;
            while x < 1600 {
                b.r(x, 128, 60, 22, 0x1A1A2A);
                b.r(x + 2, 130, 56, 18, 0x2A8A4A);
                b.raw_text("SALIDA", x + 8, 136, 0xFFFFFF, 1);
                b.r(x + 90, 96, 3, 128, 0x2A2A3A);
                b.r(x + 90, 96, 20, 3, 0x2A2A3A);
                b.r(x + 104, 99, 8, 4, 0xFFD23F);
                push_anim(anim, (x + 104) as f32, 99.0, 0xFFD23F, rnd.range(0.0, 6.0), 0);
                x += 300;
            }
            return b;
        }
        _ => {}
    }

    // ---------------- STREET (bronx / precinct / winter) ----------------
    let mut x = 0;
    while x < 1600 {
        let bw = (150 + rnd.pick(100) as i32).min(1600 - x);
        b.brick_wall(x, 22, bw, gy - 22, th.near.wall, th.near.mortar, &mut rnd);
        b.r(x, 20, bw, 5, th.near.trim);
        b.ra(x, 25, bw, 2, 0x000000, 0.35);
        for r in 0..2 {
            let wy = 42 + r * 44;
            let mut wx = x + 14;
            while wx + 22 < x + bw - 10 {
                b.window(wx, wy, 20, 26, rnd.chance(0.42), th.near.win_frame, th.near.win, th.near.win_lit, th.near.trim);
                wx += 34;
            }
        }
        let style = rnd.next();
        if style < 0.42 {
            let aw = th.near.awnings[rnd.pick(th.near.awnings.len())];
            b.r(x + 10, 152, bw - 20, 72, 0x14101E);
            b.r(x + 16, 172, (bw - 86).max(10), 46, if rnd.chance(0.5) { 0x3A4A6A } else { 0x2A2038 });
            b.ra(x + 20, 176, 10, 30, 0xFFDC8C, 0.25);
            b.r(x + bw - 62, 164, 34, 60, th.near.door);
            b.r(x + bw - 62, 164, 34, 3, th.near.trim);
            b.r(x + bw - 36, 194, 3, 3, 0xFFD23F);
            b.r(x + 8, 146, bw - 16, 12, aw);
            let mut sx = x + 8;
            while sx < x + bw - 16 {
                b.ra(sx, 146, 6, 12, 0x000000, 0.25);
                sx += 12;
            }
            let name = th.near.signs[rnd.pick(th.near.signs.len())];
            let sw = (18 + name.len() as i32 * 6).min(bw - 28);
            b.r(x + 14, 128, sw, 16, 0x0D0A18);
            b.raw_text(name, x + 20, 132, th.neon[rnd.pick(th.neon.len())], 1);
        } else if style < 0.74 {
            b.r(x + 14, 152, bw - 28, 72, th.near.shutter);
            let mut sy = 156;
            while sy < 224 {
                b.ra(x + 14, sy, bw - 28, 1, 0x000000, 0.25);
                sy += 5;
            }
            b.r(x + 14, 148, bw - 28, 4, th.near.trim);
            if th.graffiti {
                let pal = pal_from(th, &mut rnd);
                let word = pick_graffiti(&mut rnd);
                let sc = 2;
                let maxx = (bw - 40 - word.len() as i32 * 6 * sc).max(1);
                let gx = x + 20 + rnd.pick(maxx as usize) as i32;
                b.graffiti_word(gx, 164 + rnd.pick(8) as i32, word, pal, sc, &mut rnd);
            }
        } else {
            b.r(x + 18, 168, 30, 56, th.near.door);
            b.r(x + 18, 168, 30, 3, th.near.trim);
            if th.graffiti {
                let pal = pal_from(th, &mut rnd);
                let word = pick_graffiti(&mut rnd);
                let sc = if bw > 190 { 3 } else { 2 };
                let maxx = (bw - 70 - word.len() as i32 * 6 * sc).max(1);
                let gx = x + 58 + rnd.pick(maxx as usize) as i32;
                b.graffiti_word(gx, 156 + rnd.pick(12) as i32, word, pal, sc, &mut rnd);
            }
        }
        if th.graffiti {
            for _ in 0..2 {
                let tx = x + 8 + rnd.pick((bw - 46).max(1) as usize) as i32;
                let ty = 192 + rnd.pick(16) as i32;
                let col = th.neon[rnd.pick(th.neon.len())];
                b.tag(tx, ty, 24 + rnd.pick(24) as i32, 8 + rnd.pick(8) as i32, col, &mut rnd);
            }
        }
        if rnd.chance(0.45) {
            let fx = x + 20 + rnd.pick((bw - 70).max(10) as usize) as i32;
            b.fire_escape(fx, 38, &mut rnd);
        }
        x += bw;
    }
    if th.special == Special::Winter {
        // snow caps + string lights
        let mut sx = 0;
        while sx < 1600 {
            let h = 2 + (hashf(sx as f32) * 4.0) as i32;
            b.r(sx, gy - h, 26, h, 0xF0F6FF);
            sx += 26;
        }
        let mut sx = 30;
        while sx < 1600 {
            b.r(sx, 18, 60, 4, 0xF0F6FF);
            sx += 110;
        }
        let mut sx = 0;
        while sx < 1600 {
            for i in 0..10 {
                let col = [0xFF3D8B, 0xFFD23F, 0x2DE2E6, 0x7DFF6B][i % 4];
                b.r(sx + i as i32 * 18, 30 + ((i as f32 * 1.1).sin() * 6.0) as i32, 4, 4, col);
            }
            sx += 300;
        }
    }

    // ---- street props ----
    for i in 0..14 {
        let px = 50 + i * 114 + rnd.pick(30) as i32;
        let prop = th.props[rnd.pick(th.props.len())];
        match prop {
            Prop::Lamp => {
                b.r(px, 108, 3, 116, 0x1E1E2E);
                b.r(px, 108, 22, 3, 0x1E1E2E);
                b.r(px + 17, 111, 8, 4, if th.special == Special::Winter { 0xDFE8FF } else { 0xFFD23F });
                b.ra(px + 12, 115, 18, 26, 0xFFDC8C, 0.16);
                push_anim(anim, (px + 17) as f32, 111.0, 0xFFD23F, rnd.range(0.0, 6.0), 0);
            }
            Prop::Hydrant => {
                b.r(px, 210, 8, 14, 0xC62828);
                b.r(px - 2, 214, 12, 3, 0xC62828);
                b.r(px + 1, 206, 6, 4, 0xC62828);
                b.r(px + 6, 212, 2, 10, 0x8A1A1A);
            }
            Prop::Trash => {
                b.r(px, 204, 16, 20, 0x4A4A5A);
                b.r(px - 1, 202, 18, 3, 0x6A6A80);
                b.r(px + 3, 208, 2, 14, 0x2A2A3A);
                b.r(px + 10, 208, 2, 14, 0x2A2A3A);
            }
            Prop::Cab => {
                let cy = 196;
                b.r(px, cy + 6, 74, 16, 0xFFC21A);
                b.r(px, cy + 16, 74, 6, 0xE0A800);
                b.r(px + 16, cy, 40, 8, 0xFFD23F);
                b.r(px + 19, cy + 1, 15, 6, 0x1A1A2A);
                b.r(px + 37, cy + 1, 15, 6, 0x1A1A2A);
                b.r(px + 8, cy + 20, 14, 8, 0x111111);
                b.r(px + 52, cy + 20, 14, 8, 0x111111);
                b.r(px + 12, cy + 23, 6, 3, 0x555555);
                b.r(px + 56, cy + 23, 6, 3, 0x555555);
                b.r(px + 30, cy + 8, 14, 4, 0x1A1A1A);
                b.r(px + 4, cy + 10, 5, 3, 0xFFFFFF);
                for k in 0..6 {
                    b.r(px + 18 + k * 7, cy + 14, 4, 3, 0x111111);
                }
                b.tag(px + 44, cy + 8, 24, 6, 0xFF3D8B, &mut rnd);
            }
            Prop::PoliceCar => {
                let cy = 198;
                b.r(px, cy + 6, 70, 16, 0xE8E8F4);
                b.r(px + 22, cy + 6, 26, 16, 0x2255C9);
                b.r(px + 16, cy, 38, 8, 0xD8D8E8);
                b.r(px + 19, cy + 1, 14, 6, 0x1A1A2A);
                b.r(px + 36, cy + 1, 14, 6, 0x1A1A2A);
                b.r(px + 8, cy + 20, 14, 8, 0x111111);
                b.r(px + 50, cy + 20, 14, 8, 0x111111);
                b.r(px + 26, cy - 4, 8, 4, 0xFF3D3D);
                b.r(px + 34, cy - 4, 8, 4, 0x3D8BFF);
                anim.push(AnimProp { x: (px + 26) as f32, y: (cy - 4) as f32, w: 8.0, h: 4.0, color: 0xFF3D3D, phase: rnd.range(0.0, 6.0), kind: 3 });
            }
            Prop::Barrier => {
                b.r(px, 206, 44, 8, 0xE8E8F0);
                for k in 0..4 {
                    b.r(px + k * 12, 206, 6, 8, 0xFF7A1A);
                }
                b.r(px + 4, 214, 4, 10, 0x8A8A9A);
                b.r(px + 36, 214, 4, 10, 0x8A8A9A);
            }
            Prop::Snowman => {
                b.r(px + 2, 206, 16, 14, 0xF0F6FF);
                b.r(px + 5, 194, 10, 12, 0xF0F6FF);
                b.r(px + 7, 198, 2, 2, 0x1A1A2A);
                b.r(px + 12, 198, 2, 2, 0x1A1A2A);
                b.r(px + 9, 202, 4, 2, 0x1A1A2A);
                b.r(px + 15, 200, 4, 2, 0xFF7A1A);
                b.r(px + 4, 190, 12, 4, 0xC62828);
            }
            Prop::Container => {
                let cols: [[u32; 2]; 4] = [[0xB5453A, 0x8A2F28], [0x2F6A8A, 0x1E4A66], [0x3A8A5A, 0x2A6644], [0xC98A2A, 0x9A661A]];
                let cc = cols[rnd.pick(4)];
                b.r(px, 158, 104, 66, cc[1]);
                b.r(px + 3, 161, 98, 60, cc[0]);
                let mut sx = px + 10;
                while sx < px + 98 {
                    b.r(sx, 162, 2, 58, cc[1]);
                    sx += 9;
                }
                b.raw_text("CARGA", px + 12, 176, 0xF4F1FF, 1);
                let col = th.neon[rnd.pick(th.neon.len())];
                b.tag(px + 40, 190, 46, 14, col, &mut rnd);
            }
            Prop::Barrel => {
                b.r(px, 204, 14, 20, 0x4A5A6A);
                b.r(px, 206, 14, 2, 0x7A8AA0);
                b.r(px, 218, 14, 2, 0x7A8AA0);
                b.r(px + 4, 210, 6, 4, 0xFFD23F);
            }
            Prop::Forklift => {
                b.r(px, 198, 34, 18, 0xC98A1A);
                b.r(px + 8, 184, 4, 16, 0xC98A1A);
                b.r(px + 8, 184, 22, 3, 0xC98A1A);
                b.r(px + 4, 214, 10, 10, 0x111111);
                b.r(px + 22, 214, 10, 10, 0x111111);
                b.r(px + 34, 190, 3, 34, 0x8A8A9A);
                b.r(px + 34, 220, 14, 3, 0x8A8A9A);
            }
            Prop::Camera => {
                b.r(px, 76, 16, 8, 0x5A5A70);
                b.r(px + 10, 79, 3, 3, 0xFF3D3D);
                b.r(px + 14, 80, 4, 4, 0x2A2A3A);
                push_anim(anim, (px + 10) as f32, 79.0, 0xFF3D3D, rnd.range(0.0, 6.0), 6);
            }
            Prop::Steam => {
                anim.push(AnimProp { x: px as f32, y: GY, w: 0.0, h: 0.0, color: 0xFFFFFF, phase: rnd.range(0.0, 6.0), kind: 2 });
            }
            Prop::Banner => {
                b.r(px, 120, 22, 80, 0x8A1020);
                b.r(px + 4, 132, 14, 4, 0xFFD23F);
                b.r(px + 9, 138, 4, 40, 0xFFD23F);
                b.r(px + 4, 160, 14, 4, 0xFFD23F);
            }
            _ => {}
        }
    }
    b
}

// ============================================================ BACKGROUND
pub struct Bg {
    pub theme: ThemeId,
    pub ai: Option<Texture2D>,
    pub far: Option<Texture2D>,
    pub mid: Option<Texture2D>,
    pub near: Option<Texture2D>,
    pub far_w: f32,
    pub mid_w: f32,
    pub near_w: f32,
    pub anim: Vec<AnimProp>,
    pub clouds: Vec<(f32, f32, f32, f32, f32)>,
    pub stars: Vec<(f32, f32, f32, f32)>,
    pub grad: Vec<Color>,
}

fn build_gradient(sky: &[u32]) -> Vec<Color> {
    let n = 48;
    let mut out = Vec::with_capacity(n);
    if sky.is_empty() {
        return out;
    }
    for i in 0..n {
        let tt = i as f32 / (n - 1) as f32;
        let seg = tt * (sky.len() - 1) as f32;
        let idx = (seg.floor() as usize).min(sky.len() - 2);
        let frac = seg - idx as f32;
        let a = rgb(sky[idx]);
        let b = rgb(sky[idx + 1]);
        out.push(Color::new(lerpf(a.r, b.r, frac), lerpf(a.g, b.g, frac), lerpf(a.b, b.b, frac), 1.0));
    }
    out
}

impl Bg {
    pub fn new(level: &LevelDef) -> Self {
        let th = theme(level.theme);
        let ai = crate::art::bg(level.theme);
        if ai.is_some() {
            let mut rnd = Rng::new(level.seed.wrapping_mul(7919) + 9);
            let mut clouds = Vec::new();
            for _ in 0..7 {
                clouds.push((rnd.range(0.0, 560.0), rnd.range(20.0, 110.0), rnd.range(40.0, 110.0), rnd.range(8.0, 16.0), rnd.range(3.0, 9.0)));
            }
            let mut stars = Vec::new();
            for _ in 0..70 {
                stars.push((rnd.range(0.0, VIEW_W), rnd.range(0.0, 150.0), rnd.range(0.0, 6.0), if rnd.chance(0.2) { 2.0 } else { 1.0 }));
            }
            return Bg {
                theme: level.theme,
                ai,
                far: None,
                mid: None,
                near: None,
                far_w: 0.0,
                mid_w: 0.0,
                near_w: 0.0,
                anim: Vec::new(),
                clouds,
                stars,
                grad: Vec::new(),
            };
        }
        let seed = level.seed.wrapping_mul(7919);
        let mut anim: Vec<AnimProp> = Vec::new();
        let far = make_far(th, seed + 1);
        let mid = make_mid(th, seed + 2, &mut anim);
        let near = make_near(th, seed + 3, &mut anim);
        let mut rnd = Rng::new(seed + 9);
        let mut clouds = Vec::new();
        for _ in 0..7 {
            clouds.push((rnd.range(0.0, 560.0), rnd.range(20.0, 110.0), rnd.range(40.0, 110.0), rnd.range(8.0, 16.0), rnd.range(3.0, 9.0)));
        }
        let mut stars = Vec::new();
        for _ in 0..70 {
            stars.push((rnd.range(0.0, VIEW_W), rnd.range(0.0, 150.0), rnd.range(0.0, 6.0), if rnd.chance(0.2) { 2.0 } else { 1.0 }));
        }
        Bg {
            theme: level.theme,
            ai: None,
            far: Some(far.to_texture()),
            mid: Some(mid.to_texture()),
            near: Some(near.to_texture()),
            far_w: 960.0,
            mid_w: 1280.0,
            near_w: 1600.0,
            anim,
            clouds,
            stars,
            grad: build_gradient(th.sky),
        }
    }

    fn blit(&self, tex: &Texture2D, w: f32, cam_x: f32, speed: f32) {
        let off = ((cam_x * speed) % w + w) % w;
        draw_texture(tex, -off.round(), 0.0, WHITE);
        draw_texture(tex, (w - off).round(), 0.0, WHITE);
    }

    pub fn draw(&self, cam_x: f32, t: f32) {
        let th = theme(self.theme);
        if let Some(tex) = &self.ai {
            // AI key-art background (512x288) with a slow horizontal pan (480x270 window).
            let pan = ((cam_x * 0.035) % 32.0 + 32.0) % 32.0;
            draw_texture_ex(
                tex,
                0.0,
                0.0,
                WHITE,
                DrawTextureParams { source: Some(Rect::new(pan.round(), 9.0, VIEW_W, VIEW_H)), dest_size: Some(vec2(VIEW_W, VIEW_H)), ..Default::default() },
            );
            self.draw_weather(th, t);
            return;
        }
        // ---- SKY ----
        if !th.sky.is_empty() {
            let bands = self.grad.len();
            let bh = VIEW_H / bands as f32;
            for (i, col) in self.grad.iter().enumerate() {
                draw_rectangle(0.0, i as f32 * bh, VIEW_W, bh + 1.0, *col);
            }
            if th.stars {
                for s in &self.stars {
                    let a = 0.35 + 0.65 * (t * 1.4 + s.2).sin().abs();
                    draw_rectangle(s.0, s.1, s.3, s.3, rgba(0xFFFFFF, a));
                }
            }
            if let Some((sx, sy, r, col, glow)) = th.sun {
                let px = (VIEW_W * sx - cam_x * 0.03).round();
                let py = (VIEW_H * sy).round();
                draw_circle(px, py, r * 2.2, rgba(glow, 0.22));
                draw_circle(px, py, r * 1.5, rgba(glow, 0.35));
                draw_circle(px, py, r, rgb(col));
                let stripe = th.sky[1.min(th.sky.len() - 1)];
                for i in 0..3 {
                    draw_rectangle(px - r, py + 4.0 + i as f32 * 6.0, r * 2.0, 2.0, rgb(stripe));
                }
            }
            if let Some((mx, my, r, col)) = th.moon {
                let px = (VIEW_W * mx - cam_x * 0.02).round();
                let py = (VIEW_H * my).round();
                draw_circle(px, py, r * 2.0, rgba(0xFFFFFF, 0.12));
                draw_circle(px, py, r, rgb(col));
                draw_circle(px - 4.0, py - 3.0, 3.0, rgba(0x000000, 0.12));
                draw_circle(px + 5.0, py + 4.0, 2.0, rgba(0x000000, 0.12));
            }
            if let Some(cloud_col) = th.cloud {
                for cl in &self.clouds {
                    let cx = ((cl.0 + t * cl.4 - cam_x * 0.05) % 600.0 + 600.0) % 600.0 - 60.0;
                    let c = rgba(cloud_col, 0.5);
                    draw_rectangle(cx.round(), cl.1.round(), cl.2.round(), cl.3.round(), c);
                    draw_rectangle((cx + cl.2 * 0.2).round(), (cl.1 - cl.3 * 0.5).round(), (cl.2 * 0.5).round(), (cl.3 * 0.6).round(), c);
                    draw_rectangle((cx - cl.2 * 0.1).round(), (cl.1 + cl.3 * 0.3).round(), (cl.2 * 1.15).round(), (cl.3 * 0.5).round(), c);
                }
            }
        } else {
            draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, rgb(th.far.1));
            for i in 0..8 {
                let lx = ((i as f32 * 90.0 - cam_x * 0.5) % 720.0 + 720.0) % 720.0 - 60.0;
                draw_rectangle(lx, 6.0, 30.0, 3.0, rgba(0xFFFFFF, 0.05));
            }
        }
        // ---- PARALLAX LAYERS ----
        if let Some(t) = &self.far {
            self.blit(t, self.far_w, cam_x, 0.12);
        }
        if let Some(t) = &self.mid {
            self.blit(t, self.mid_w, cam_x, 0.30);
        }
        if let Some(t) = &self.near {
            self.blit(t, self.near_w, cam_x, 0.62);
        }

        // ---- ANIMATED PROPS ----
        for a in &self.anim {
            let sx = a.x - cam_x * 0.62;
            if sx < -80.0 || sx > VIEW_W + 80.0 {
                continue;
            }
            match a.kind {
                1 => {
                    let flick = 0.55 + 0.45 * (t * 3.0 + a.phase).sin();
                    draw_rectangle(sx, a.y, a.w, a.h, rgba(a.color, 0.25 + 0.35 * flick));
                    if (t * 9.0 + a.phase).sin() > 0.85 {
                        draw_rectangle(sx + 3.0, a.y + 3.0, a.w - 6.0, 2.0, rgba(0xFFFFFF, 0.5));
                    }
                }
                0 => {
                    let tri = vec![vec2(sx + 4.0, a.y + 4.0), vec2(sx - 16.0, a.y + 44.0), vec2(sx + 24.0, a.y + 44.0)];
                    draw_triangle(tri[0], tri[1], tri[2], rgba(0xFFE196, 0.14));
                    if (t * 5.0 + a.phase).sin() > 0.7 {
                        draw_rectangle(sx + 2.0, a.y + 1.0, 4.0, 3.0, rgba(0xFFFFDC, 0.7));
                    }
                }
                2 => {
                    for k in 0..4 {
                        let ph = (t * 0.5 + a.phase + k as f32 * 0.25) % 1.0;
                        let r = 4.0 + ph * 12.0;
                        let px = sx + (ph * 6.0 + k as f32).sin() * 6.0 - r / 2.0;
                        draw_rectangle(px.round(), (GY - 10.0 - ph * 54.0 - r / 2.0).round(), r.round(), r.round(), rgba(0xDCDCFF, 0.22 * (1.0 - ph)));
                    }
                }
                3 => {
                    let on = (t * 12.0 + a.phase).sin() > 0.0;
                    draw_rectangle(sx, a.y, 8.0, 4.0, if on { rgb(0xFF3D3D) } else { rgb(0x3D8BFF) });
                }
                4 => {
                    for k in 0..3 {
                        let ph = (t * 0.6 + a.phase + k as f32 * 0.33) % 1.0;
                        draw_rectangle((sx + k as f32 * 14.0 + (ph * 8.0).sin() * 3.0).round(), (a.y + 44.0 - ph * 44.0).round(), 2.0, 2.0, rgba(0xC8FFB4, 0.6));
                    }
                }
                5 => {
                    let on = 0.5 + 0.5 * (t * 4.0 + a.phase).sin();
                    draw_rectangle(sx, a.y, a.w, a.h, rgba(0x2DE2E6, 0.15 + 0.25 * on));
                }
                _ => {
                    let on = (t * 6.0 + a.phase).sin() > 0.2;
                    draw_rectangle(sx, a.y, 3.0, 3.0, if on { rgb(a.color) } else { rgba(0x505064, 0.6) });
                }
            }
        }

        self.draw_weather(th, t);
    }

    fn draw_weather(&self, th: &'static Theme, t: f32) {
        // ---- WEATHER ----
        match th.weather {
            Weather::Snow => {
                for i in 0..60 {
                    let sp = 18.0 + (i % 7) as f32 * 5.0;
                    let px = ((i as f32 * 83.7 + (t * 1.3 + i as f32).sin() * 14.0 + t * 6.0) % (VIEW_W + 30.0) + VIEW_W + 30.0) % (VIEW_W + 30.0) - 15.0;
                    let py = ((i as f32 * 47.3 + t * sp) % (VIEW_H + 20.0)) - 10.0;
                    let s = if i % 5 == 0 { 2.0 } else { 1.0 };
                    draw_rectangle(px.round(), py.round(), s, s, rgba(0xFFFFFF, 0.85));
                }
            }
            Weather::Embers => {
                for i in 0..26 {
                    let px = ((i as f32 * 71.3 + (t * 0.9 + i as f32 * 2.0).sin() * 12.0) % VIEW_W + VIEW_W) % VIEW_W;
                    let py = VIEW_H - (((i as f32 * 39.1 + t * (14.0 + (i % 5) as f32 * 6.0)) % (VIEW_H + 20.0)));
                    let col = if i % 3 == 0 { rgba(0xFFD23F, 0.75) } else { rgba(0xFF5A32, 0.7) };
                    draw_rectangle(px.round(), py.round(), 2.0, 2.0, col);
                }
                if (t * 0.83).sin() > 0.975 {
                    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, rgba(0xFFF0F0, 0.22));
                }
            }
            Weather::Spores => {
                for i in 0..22 {
                    let px = ((i as f32 * 97.3 + (t * 0.7 + i as f32).sin() * 18.0 + t * 4.0) % (VIEW_W + 20.0) + VIEW_W + 20.0) % (VIEW_W + 20.0) - 10.0;
                    let py = ((i as f32 * 53.1 + (t * 0.9 + i as f32 * 2.0).sin() * 10.0 + VIEW_H) % VIEW_H);
                    draw_rectangle(px.round(), py.round(), 2.0, 2.0, rgba(0x7DFF6B, 0.5));
                }
            }
            Weather::None => {}
        }
        if th.lightning && (t * 0.83).sin() > 0.985 {
            draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, rgba(0xFFFFFF, 0.18));
        }
    }
}
