//! Animated ASCII wallpapers: CPU-rendered character scenes written into `rune::Pixels`.
//!
//! Port of the procedural character-field pipeline from `antigravity-ascii-wallpapers` (MIT),
//! plus DragonCode's theme picker metadata.

use rune::{Pixels, Tx};
use std::time::Duration;

mod font_data;

// ---------------------------------------------------------------------------------------------
// Themes

pub struct BgStop(pub f32, pub &'static str);
pub enum GlowX {
    /// Fraction of the view width.
    W(f32),
    /// Fraction of the view height (left side).
    H(f32),
    /// `width - height * f`.
    RightSubH(f32),
}
pub struct BgGlow {
    pub x: GlowX,
    pub y: f32,
    pub r: f32,
    pub color: &'static str,
}
pub struct BgSpec {
    pub stops: &'static [BgStop],
    pub glows: &'static [BgGlow],
    pub dunes: bool,
}

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub light: bool,
    pub category: &'static str,
    pub tags: &'static str,
    pub accent: &'static str,
    pub sky: &'static str,
    pub floor: &'static str,
    pub beam: &'static str,
    pub ink: &'static str,
    pub ink_a: f32,
    pub pal: &'static [&'static str],
    pub bg: BgSpec,
}

const NONE: &[BgGlow] = &[];

pub static THEMES: [Theme; 13] = [
    Theme {
        id: "clouds", name: "Cloud Drift", light: true, category: "scenes", tags: "sky clouds weather blue day",
        accent: "#367ca6", sky: "#b4d9ee", floor: "#cceaf8", beam: "#62b9f1", ink: "#8aa8bd", ink_a: 0.42,
        pal: &["#ffffff", "#f4f9fd", "#cfe1ee", "#ffffff", "#4b7592", "#ecf8ff"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#5aaee6"), BgStop(0.6, "#a6d6f3"), BgStop(1.0, "#d3eefb")],
            glows: &[BgGlow { x: GlowX::W(0.86), y: 0.04, r: 0.8, color: "#fff6dcd0" }],
            dunes: false,
        },
    },
    Theme {
        id: "custom", name: "Your background", light: false, category: "scenes", tags: "upload image photo picture wallpaper custom background",
        accent: "#8d9cb8", sky: "#0b0f16", floor: "#05070b", beam: "#61708c", ink: "#000000", ink_a: 0.3,
        pal: &["#262b36", "#3d4659", "#61708c", "#8d9cb8", "#c3cee2", "#eef2f9"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#0b0f16"), BgStop(1.0, "#05070b")],
            glows: NONE,
            dunes: false,
        },
    },
    Theme {
        id: "aurora", name: "Aurora", light: false, category: "space", tags: "northern lights night sky stars green",
        accent: "#7cf2b4", sky: "#061220", floor: "#0d2233", beam: "#1f6b62", ink: "#0a1622", ink_a: 0.5,
        pal: &["#c9ffe4", "#62f0aa", "#2fc0a8", "#a27cff", "#ff86cc", "#1c3450", "#0d1a29", "#d3e3f3", "#e8f0ff", "#2a6f72"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#030915"), BgStop(0.55, "#0a1d2e"), BgStop(0.8, "#10354a"), BgStop(1.0, "#081828")],
            glows: &[BgGlow { x: GlowX::W(0.5), y: 0.45, r: 0.9, color: "#22c49a24" }],
            dunes: false,
        },
    },
    Theme {
        id: "koi", name: "Koi Pond", light: false, category: "sea", tags: "fish pond water japan zen garden",
        accent: "#dfc890", sky: "#315c4f", floor: "#1c493e", beam: "#8ce2bd", ink: "#2a3b2f", ink_a: 0.5,
        pal: &["#8fe3c0", "#f6f3e8", "#ef7d3a", "#cf3d2e", "#1b2621", "#78b858", "#4a8a3c", "#f7b9cd", "#5aa489"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#3c6f5f"), BgStop(0.5, "#27594b"), BgStop(1.0, "#183f35")],
            glows: &[BgGlow { x: GlowX::W(0.5), y: 0.5, r: 0.9, color: "#000c0820" }],
            dunes: false,
        },
    },
    Theme {
        id: "jelly", name: "Jellyfish", light: false, category: "sea", tags: "ocean sea underwater pink blue deep",
        accent: "#e8a7d0", sky: "#0c2e3e", floor: "#07111f", beam: "#286db0", ink: "#3a2346", ink_a: 0.5,
        pal: &["#f5a8d9", "#c79ff5", "#f8c8a4", "#fff0fa", "#a5c8f2", "#5a7fc4", "#8e6bd0"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#14466a"), BgStop(0.4, "#0b2741"), BgStop(1.0, "#040b18")],
            glows: &[BgGlow { x: GlowX::W(0.5), y: 0.0, r: 0.9, color: "#4fa0e030" }],
            dunes: false,
        },
    },
    Theme {
        id: "sakura", name: "Sakura", light: true, category: "nature", tags: "cherry blossom pink petals japan spring",
        accent: "#c2557d", sky: "#f6dfe7", floor: "#fbeef2", beam: "#f3b8cc", ink: "#a65a74", ink_a: 0.34,
        pal: &["#f59cbc", "#fdd3e2", "#c9446f", "#5a3a40", "#ec8fb0", "#f4d4df", "#ffffff", "#ecbccd"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#f7c9d8"), BgStop(0.6, "#fbe3eb"), BgStop(1.0, "#fdf1f5")],
            glows: &[BgGlow { x: GlowX::W(0.5), y: 0.78, r: 0.5, color: "#fff4e6c0" }],
            dunes: false,
        },
    },
    Theme {
        id: "fireflies", name: "Fireflies", light: false, category: "nature", tags: "forest night green lights bugs meadow",
        accent: "#d5e59d", sky: "#071a17", floor: "#102b21", beam: "#1b493a", ink: "#020906", ink_a: 0.5,
        pal: &["#fbffb8", "#d8ef6f", "#7f9e3c", "#04100b", "#0a1d15", "#4f8a55", "#123224"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#0b2a26"), BgStop(0.6, "#16392f"), BgStop(1.0, "#1e4433")],
            glows: &[BgGlow { x: GlowX::W(0.5), y: 0.7, r: 0.8, color: "#9cd07a22" }],
            dunes: false,
        },
    },
    Theme {
        id: "dunes", name: "Ember Dunes", light: false, category: "scenes", tags: "desert sunset sand orange sun dunes",
        accent: "#ffb46b", sky: "#2b1534", floor: "#8a4a32", beam: "#c86a3e", ink: "#6a3424", ink_a: 0.3,
        pal: &["#ffe7b0", "#ff9d5c", "#ffd08c", "#e98f58", "#a4523f", "#5e2e4c", "#f6dcc0", "#2c1428", "#ffb070", "#ffc98a", "#8a4150"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#140a24"), BgStop(0.38, "#4a1d42"), BgStop(0.64, "#d4643c"), BgStop(0.75, "#f08a4a"), BgStop(1.0, "#5a2a2a")],
            glows: &[BgGlow { x: GlowX::RightSubH(0.36), y: 0.6, r: 0.75, color: "#ffb36080" }],
            dunes: true,
        },
    },
    Theme {
        id: "rain", name: "Night Rain", light: false, category: "scenes", tags: "city rain night neon blue buildings",
        accent: "#ffd27a", sky: "#0a1120", floor: "#141d31", beam: "#24365a", ink: "#0b1220", ink_a: 0.5,
        pal: &["#8fb0e6", "#1c2742", "#26345a", "#ffd27a", "#ff9f5a", "#5d7cb5", "#cfe0ff", "#9fd0ff", "#ff5fa2"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#070c18"), BgStop(0.6, "#101a30"), BgStop(0.9, "#1a2848"), BgStop(1.0, "#0b1222")],
            glows: &[BgGlow { x: GlowX::W(0.5), y: 0.92, r: 0.6, color: "#ff9f5a1c" }],
            dunes: false,
        },
    },
    Theme {
        id: "snow", name: "Snowfall", light: true, category: "scenes", tags: "winter snow cabin pine trees cold white",
        accent: "#3a6f96", sky: "#c7d9e8", floor: "#eef4f9", beam: "#ffffff", ink: "#6f8ba1", ink_a: 0.36,
        pal: &["#ffffff", "#20443a", "#2e5e4d", "#f7fbff", "#ffffff", "#dbe7f0", "#b3c8da", "#6b4b36", "#ffd27a", "#f4f8fc"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#9fbbd6"), BgStop(0.55, "#c4d7e8"), BgStop(1.0, "#e9f1f8")],
            glows: NONE,
            dunes: false,
        },
    },
    Theme {
        id: "galaxy", name: "Spiral Galaxy", light: false, category: "space", tags: "space stars nebula spiral cosmic purple",
        accent: "#b9a3ff", sky: "#06051a", floor: "#0e0a26", beam: "#3a2a7a", ink: "#0a0718", ink_a: 0.5,
        pal: &["#fff4dc", "#f4a6d8", "#8fb8ff", "#b8a8ff", "#c45ab0", "#3fb8c0", "#e8ecff", "#ffe9a8"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#04030e"), BgStop(0.6, "#0a0820"), BgStop(1.0, "#110a26")],
            glows: &[
                BgGlow { x: GlowX::RightSubH(0.42), y: 0.42, r: 0.6, color: "#6a4ab030" },
                BgGlow { x: GlowX::H(0.3), y: 0.8, r: 0.6, color: "#2a8a9a1c" },
            ],
            dunes: false,
        },
    },
    Theme {
        id: "code", name: "Digital Rain", light: false, category: "space", tags: "green code rain matrix terminal hacker",
        accent: "#5dff8a", sky: "#020b06", floor: "#04140b", beam: "#0f5a2a", ink: "#001a08", ink_a: 0.5,
        pal: &["#eaffef", "#5dff8a", "#22c25e", "#0f5a2c"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#010805"), BgStop(1.0, "#03140a")],
            glows: &[BgGlow { x: GlowX::W(0.5), y: 0.5, r: 0.9, color: "#0a4a2030" }],
            dunes: false,
        },
    },
    Theme {
        id: "matrixrain", name: "Emerald Matrix", light: false, category: "space", tags: "green digital rain code columns emerald",
        accent: "#00e676", sky: "#030a06", floor: "#06190e", beam: "#00e676", ink: "#020804", ink_a: 0.4,
        pal: &["#c8ffe0", "#00e676", "#00b85c", "#086e3b", "#053b20"],
        bg: BgSpec {
            stops: &[BgStop(0.0, "#020805"), BgStop(1.0, "#061a0f")],
            glows: NONE,
            dunes: false,
        },
    },
];

pub fn themes() -> &'static [Theme] {
    &THEMES
}

pub fn theme(id: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|t| t.id == id)
}

pub fn valid_theme(id: &str) -> bool {
    id.is_empty() || id == "off" || theme(id).is_some()
}

pub fn theme_accent(id: &str) -> Option<&'static str> {
    theme(id).map(|t| t.accent)
}

/// Picker filters: categories plus the JS tone switches.
pub const FILTERS: [(&str, &str); 8] = [
    ("all", "All"),
    ("scenes", "Scenes"),
    ("sea", "Sea"),
    ("nature", "Nature"),
    ("space", "Space"),
    ("dark", "Dark"),
    ("light", "Light"),
    ("minimal", "Minimal"),
];

pub fn matches(t: &Theme, filter: &str, query: &str) -> bool {
    let mode_ok = match filter {
        "dark" => !t.light,
        "light" => t.light,
        "minimal" => t.category == "minimal",
        "all" => true,
        other => t.category == other,
    };
    if !mode_ok {
        return false;
    }
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let hay = format!(
        "{} {} {} {} {} builtin original default",
        t.name,
        t.id,
        t.category,
        t.tags,
        if t.light { "light" } else { "dark" }
    )
    .to_lowercase();
    q.split_whitespace().all(|w| hay.contains(w))
}

pub fn visible(filter: &str, query: &str) -> Vec<&'static Theme> {
    THEMES.iter().filter(|t| matches(t, filter, query)).collect()
}

// ---------------------------------------------------------------------------------------------
// Public look helpers

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Ascii,
    Braille,
    Blocks,
    Katakana,
}

impl Style {
    pub fn parse(s: &str) -> Self {
        match s {
            "braille" => Style::Braille,
            "blocks" => Style::Blocks,
            "katakana" => Style::Katakana,
            _ => Style::Ascii,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Style::Ascii => "ascii",
            Style::Braille => "braille",
            Style::Blocks => "blocks",
            Style::Katakana => "katakana",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Density {
    Fine,
    Normal,
    Chunky,
}

impl Density {
    pub fn parse(s: &str) -> Self {
        match s {
            "fine" => Density::Fine,
            "chunky" => Density::Chunky,
            _ => Density::Normal,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Density::Fine => "fine",
            Density::Normal => "normal",
            Density::Chunky => "chunky",
        }
    }
    fn index(self) -> usize {
        match self {
            Density::Fine => 0,
            Density::Normal => 1,
            Density::Chunky => 2,
        }
    }
    fn cell(self) -> (usize, usize) {
        [(7, 11), (9, 14), (12, 18)][self.index()]
    }
}

pub fn speed_mult(v: u8) -> f64 {
    // 10..=100 maps to roughly 0.2x..2x, 50 is 1x.
    (v.clamp(10, 100) as f64) / 50.0
}

// ---------------------------------------------------------------------------------------------
// Math helpers (ported from wallpaper-scenes.js)

#[inline]
fn hash(x: i32, y: i32) -> f64 {
    let mut h = x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263);
    h = (h ^ ((h as u32 >> 13) as i32)).wrapping_mul(1274126177);
    let u = (h ^ ((h as u32 >> 16) as i32)) as u32;
    u as f64 / 4294967296.0
}

#[inline]
fn noise(x: f64, y: f64) -> f64 {
    let xi = x.floor();
    let yi = y.floor();
    let xf = x - xi;
    let yf = y - yi;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let a = hash(xi as i32, yi as i32);
    let b = hash(xi as i32 + 1, yi as i32);
    let c = hash(xi as i32, yi as i32 + 1);
    let d = hash(xi as i32 + 1, yi as i32 + 1);
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

#[inline]
fn fbm(x: f64, y: f64) -> f64 {
    noise(x, y) * 0.57 + noise(x * 2.03 + 17.1, y * 2.03 + 9.7) * 0.29 + noise(x * 4.07 + 3.3, y * 4.07 + 41.9) * 0.14
}

#[inline]
fn tri(x: f64) -> f64 {
    1.0 - (2.0 * (x - x.floor()) - 1.0).abs()
}

#[inline]
fn sm(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn wrap(v: f64, m: f64) -> f64 {
    ((v % m) + m) % m
}

// ---------------------------------------------------------------------------------------------
// Scene data constants

// TG: tile glyph picks from the density ramp.
const TG: [usize; 8] = [2, 2, 7, 7, 9, 10, 1, 8];
const ALPHA: [f32; 4] = [0.45, 0.65, 0.85, 1.0];

const CLOUDS: [[f64; 4]; 10] = [
    [0.04, 0.16, 0.15, 0.02],
    [0.3, 0.1, 0.09, 0.03],
    [0.62, 0.2, 0.1, 0.025],
    [0.9, 0.14, 0.17, 0.018],
    [0.16, 0.45, 0.12, 0.022],
    [0.82, 0.48, 0.13, 0.02],
    [0.47, 0.36, 0.07, 0.035],
    [0.06, 0.78, 0.13, 0.02],
    [0.93, 0.82, 0.15, 0.017],
    [0.62, 0.7, 0.08, 0.03],
];
const BUMPS: [[f64; 3]; 4] = [[-0.55, -0.18, 0.34], [-0.15, -0.4, 0.44], [0.3, -0.32, 0.38], [0.66, -0.14, 0.26]];
const AUR: [[f64; 4]; 3] = [[-0.05, 0.62, 0.4, 1.0], [0.42, 0.66, 0.32, 0.95], [0.2, 0.6, 0.22, 0.7]];
const KOI: [[f64; 8]; 3] = [
    [0.83, 0.3, 0.1, 0.09, 0.11, 0.0, 0.3, 0.0],
    [0.86, 0.72, 0.08, 0.07, -0.09, 2.0, 0.24, 1.0],
    [0.13, 0.5, 0.06, 0.16, 0.08, 4.0, 0.27, 2.0],
];
const KOIP: [[usize; 2]; 3] = [[1, 3], [2, 1], [4, 2]];
const LILY: [[f64; 5]; 6] = [
    [0.05, 0.16, 0.1, 1.0, 0.0],
    [0.95, 0.1, 0.085, 4.0, 1.0],
    [0.93, 0.9, 0.11, 2.0, 0.0],
    [0.08, 0.87, 0.09, 5.0, 1.0],
    [0.035, 0.52, 0.06, 0.5, 0.0],
    [0.97, 0.52, 0.055, 3.0, 0.0],
];
const JELLY: [[f64; 4]; 4] = [[0.12, 0.25, 0.3, 0.0], [0.87, 0.6, 0.26, 2.0], [0.2, 1.05, 0.2, 1.0], [0.8, 1.3, 0.18, 0.0]];
const FTREES: [[f64; 3]; 4] = [[0.02, -0.05, 0.24], [0.98, 0.0, 0.22], [0.13, 0.2, 0.15], [0.88, 0.28, 0.13]];
const PINES: [[f64; 3]; 5] = [[0.06, 0.95, 0.5], [0.33, 0.97, 0.26], [-0.07, 0.94, 0.56], [-0.22, 0.98, 0.36], [-0.01, 0.9, 0.28]];
const DUNES: [[f64; 4]; 3] = [
    [0.94, 0.13, 0.42, 0.3],
    [0.8, 0.11, 0.62, 0.75],
    [0.69, 0.09, 0.95, 0.1],
];
const DUNE_COLORS: [(&str, &str); 3] = [("#7a3a34", "#c46a40"), ("#5e2e3e", "#9a4c44"), ("#442240", "#743448")];
const CUSTOM_PAL: [[u8; 3]; 6] = [
    [0x26, 0x2b, 0x36],
    [0x3d, 0x46, 0x59],
    [0x61, 0x70, 0x8c],
    [0x8d, 0x9c, 0xb8],
    [0xc3, 0xce, 0xe2],
    [0xee, 0xf2, 0xf9],
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scene {
    Custom,
    Clouds,
    Aurora,
    Koi,
    Jelly,
    Sakura,
    Fireflies,
    Dunes,
    Rain,
    Snow,
    Galaxy,
    Code,
    MatrixRain,
}

fn scene_kind(id: &str) -> Scene {
    match id {
        "custom" => Scene::Custom,
        "aurora" => Scene::Aurora,
        "koi" => Scene::Koi,
        "jelly" => Scene::Jelly,
        "sakura" => Scene::Sakura,
        "fireflies" => Scene::Fireflies,
        "dunes" => Scene::Dunes,
        "rain" => Scene::Rain,
        "snow" => Scene::Snow,
        "galaxy" => Scene::Galaxy,
        "code" => Scene::Code,
        "matrixrain" => Scene::MatrixRain,
        _ => Scene::Clouds,
    }
}

#[derive(Clone, Copy)]
struct Cell {
    v: f64,
    c: usize,
    t: bool,
    g: i32,
}

impl Cell {
    #[inline]
    fn reset(&mut self) {
        self.v = 0.0;
        self.c = 0;
        self.t = false;
        self.g = -1;
    }
}

struct CustomBuf {
    cols: usize,
    rows: usize,
    lum: Vec<f32>,
    idx: Vec<u8>,
}

struct Ctx<'a> {
    t: f64,
    a: f64,
    cw: f64,
    ch: f64,
    px: &'a [f64; 64],
    py: &'a [f64; 64],
    pz: &'a [f64; 64],
    flowers_r: &'a [[f64; 5]],
    flowers_l: &'a [[f64; 5]],
    custom: Option<&'a CustomBuf>,
}

// ---------------------------------------------------------------------------------------------
// Scene evaluation

fn cumulus(u: f64, v: f64, k: i32) -> bool {
    if v > 0.0 {
        return false;
    }
    if u * u + (v / 0.3) * (v / 0.3) < 1.0 {
        return true;
    }
    for (b, bm) in BUMPS.iter().enumerate() {
        let r = bm[2] * (0.8 + 0.4 * hash(k, b as i32));
        let du = u - bm[0];
        let dv = v - bm[1] * (0.85 + 0.3 * hash(b as i32, k));
        if du * du + dv * dv < r * r {
            return true;
        }
    }
    false
}

fn branch_y(b: f64, span: f64, right: bool) -> f64 {
    0.02 + (if right { 0.3 } else { 0.22 }) * (b.max(0.0) / span).powf(1.5)
}

fn build_branch_flowers(right: bool) -> Vec<[f64; 5]> {
    let span = if right { 0.85 } else { 0.55 };
    let mut out = Vec::new();
    for k in 0..26i32 {
        let bs = span * (0.04 + 0.037 * k as f64);
        if bs > span {
            break;
        }
        let seed = k + if right { 0 } else { 40 };
        let r = 0.026 + 0.016 * hash(seed, 9);
        out.push([
            bs + (hash(seed, 8) - 0.5) * 0.05,
            branch_y(bs, span, right) + (hash(seed, 7) - 0.5) * 0.11,
            r,
            seed as f64,
            k as f64,
        ]);
    }
    out
}

fn branch(cx: &Ctx, x: f64, y: f64, o: &mut Cell, right: bool) -> bool {
    let t = cx.t;
    let a = cx.a;
    let s = if right { a - x } else { x };
    let span = if right { 0.85 } else { 0.55 };
    if s < -0.04 || s > span + 0.06 || y > (if right { 0.44 } else { 0.36 }) {
        return false;
    }
    let sway = 0.006 * (t * 0.6 + s * 3.0).sin();
    let flowers = if right { cx.flowers_r } else { cx.flowers_l };
    for fl in flowers {
        let r = fl[2];
        let ds = s - fl[0];
        let dy = y - fl[1] - sway;
        if ds > r || ds < -r || dy > r || dy < -r {
            continue;
        }
        let d = (ds * ds + dy * dy).sqrt();
        if d > r {
            continue;
        }
        let ang = dy.atan2(ds) + fl[3] + (t * 0.4 + fl[4]).sin() * 0.2;
        let petal = r * (0.62 + 0.38 * (ang * 2.5).cos().abs());
        if d < petal {
            o.t = true;
            o.c = if d < r * 0.24 {
                2
            } else if d > petal * 0.75 {
                1
            } else {
                0
            };
            return true;
        }
    }
    if s >= 0.0 && s <= span && (y - branch_y(s, span, right) - sway).abs() < 0.02 * (1.0 - s / span) + 0.005 {
        o.t = true;
        o.c = 3;
        return true;
    }
    if s > span * 0.3 && s < span * 0.62 {
        let q = (s - span * 0.3) / (span * 0.32);
        if (y - branch_y(span * 0.3, span, right) - q * 0.12 - sway).abs() < 0.008 + 0.006 * (1.0 - q) {
            o.t = true;
            o.c = 3;
            return true;
        }
    }
    false
}

#[inline]
fn dune_y(x: f64, l: usize) -> (f64, f64) {
    let d = &DUNES[l];
    let q = x * d[2] + d[3];
    let p = q - q.floor();
    let crest = if p < 0.72 {
        (p / 0.72).powf(1.6)
    } else {
        ((1.0 - p) / 0.28).powf(0.9)
    };
    (
        d[0] - d[1] * crest - 0.012 * noise(x * 4.0 + l as f64 * 5.0, l as f64),
        p,
    )
}

#[inline]
fn slip(p: f64, l: usize) -> f64 {
    let q = (p - 0.72) / 0.28;
    if q > 0.0 {
        DUNES[l][1] * 2.2 * q.sqrt() * (1.0 - q)
    } else {
        0.0
    }
}

fn eval(scene: Scene, cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    match scene {
        Scene::Custom => eval_custom(cx, x, y, o, i, j),
        Scene::Clouds => eval_clouds(cx, x, y, o, i, j),
        Scene::Aurora => eval_aurora(cx, x, y, o, i, j),
        Scene::Koi => eval_koi(cx, x, y, o, i, j),
        Scene::Jelly => eval_jelly(cx, x, y, o, i, j),
        Scene::Sakura => eval_sakura(cx, x, y, o, i, j),
        Scene::Fireflies => eval_fireflies(cx, x, y, o, i, j),
        Scene::Dunes => eval_dunes(cx, x, y, o, i, j),
        Scene::Rain => eval_rain(cx, x, y, o, i, j),
        Scene::Snow => eval_snow(cx, x, y, o, i, j),
        Scene::Galaxy => eval_galaxy(cx, x, y, o, i, j),
        Scene::Code => eval_code(cx, x, y, o, i, j),
        Scene::MatrixRain => eval_matrix(cx, x, y, o, i, j),
    }
}

fn eval_custom(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    if let Some(b) = cx.custom {
        let (ui, uj) = (i as usize, j as usize);
        if ui >= b.cols || uj >= b.rows {
            return;
        }
        let p = uj * b.cols + ui;
        o.v = b.lum[p] as f64;
        o.c = b.idx[p] as usize;
        return;
    }
    let t = cx.t;
    let n = noise(x * 5.0 + t * 0.15, y * 5.0 - t * 0.05);
    if n > 0.7 {
        o.v = (n - 0.7) * 1.8;
        o.c = 3;
    }
}

fn eval_clouds(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let (t, a) = (cx.t, cx.a);
    for b in 0..6 {
        if (x - cx.px[b]).abs() < cx.cw * 0.5 && (y - cx.py[b]).abs() < cx.ch * 0.5 {
            o.g = cx.pz[b] as i32;
            o.c = 4;
            o.v = 1.0;
            return;
        }
    }
    for k in 0..CLOUDS.len() {
        let c = &CLOUDS[k];
        let s = c[2];
        let u = (x - cx.px[10 + k]) / s;
        let v = (y - cx.py[10 + k]) / s;
        if u < -1.15 || u > 1.15 || v < -1.0 || v > 0.05 {
            continue;
        }
        if cumulus(u, v, k as i32) {
            o.t = true;
            o.c = if v > -0.12 {
                2
            } else if !cumulus(u, v - 0.1, k as i32) {
                0
            } else {
                1
            };
            return;
        }
        if cumulus(u * 0.94, v * 0.9 - 0.02, k as i32) && hash(i, j) > 0.55 {
            o.v = 0.55;
            o.c = 3;
            o.g = 1;
            return;
        }
    }
    let _ = a;
    let h = hash(i, j);
    if h > 0.986 {
        o.v = 0.3 + 0.15 * (t * 1.5 + h * 40.0).sin();
        o.c = 5;
        o.g = 1;
    }
}

fn eval_aurora(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let (t, a) = (cx.t, cx.a);
    let far = 0.66 - 0.15 * tri(x * 1.3 + 0.2) - 0.06 * tri(x * 3.1 + 0.6) - 0.02 * noise(x * 9.0, 1.0);
    let near = 0.79 - 0.07 * tri(x * 2.2 + 0.5) - 0.03 * noise(x * 12.0, 2.0);
    let lake = 0.87;
    let mut yy = y;
    let mut refl = 1.0;
    if y > lake {
        yy = 2.0 * lake - y + 0.01 * (y * 160.0 + t * 2.0).sin();
        refl = 0.38;
    } else if y > near {
        o.t = true;
        o.c = 6;
        return;
    } else if y > far {
        o.t = true;
        o.c = if y < far + 0.03 && noise(x * 36.0, y * 36.0) > 0.35 { 7 } else { 5 };
        return;
    }
    let mut v = 0.0;
    let mut c = 1usize;
    for l in 0..3 {
        let cc = &AUR[l];
        let s = (x - a * cc[0]) / (a * cc[1]);
        if s < 0.0 || s > 1.0 {
            continue;
        }
        let env = sm(0.0, 0.18, s) * sm(0.0, 0.18, 1.0 - s);
        let hem = cc[2] + 0.07 * (s * 5.2 + t * 0.09 + l as f64 * 2.0).sin() + 0.035 * (s * 13.0 - t * 0.15 + l as f64).sin();
        let d = hem - yy;
        if d < -0.02 {
            continue;
        }
        let rise = if d < 0.0 { 1.0 + d * 50.0 } else { (-d * (2.6 + l as f64 * 0.8)).exp() };
        let ray = 0.45 + 0.55 * noise(s * 60.0 + l as f64 * 9.0, t * 0.18 + l as f64);
        let pulse = 0.7 + 0.3 * (s * 7.0 - t * 0.35 + l as f64 * 1.7).sin();
        let inten = env * rise * ray * pulse * cc[3];
        if inten > v {
            v = inten;
            c = if d < 0.025 {
                0
            } else if d < 0.08 {
                1
            } else if d < 0.17 {
                2
            } else if l == 1 {
                4
            } else {
                3
            };
        }
    }
    v *= refl;
    if v > 0.08 {
        o.v = v.min(1.0);
        o.c = c;
        if v > 0.78 && refl == 1.0 && c == 0 {
            o.t = true;
        } else if refl < 1.0 {
            o.g = if v > 0.25 { 14 } else { -1 };
        }
        return;
    }
    if y > lake {
        if noise(x * 14.0, y * 60.0 + t * 0.4) > 0.74 {
            o.v = 0.25;
            o.c = 9;
            o.g = 14;
        }
        return;
    }
    let h = hash(i, j);
    if h > 0.985 {
        o.v = (if h > 0.997 { 0.9 } else { 0.35 }) * (0.6 + 0.4 * (t * 2.0 + h * 90.0).sin());
        o.c = 8;
        o.g = if h > 0.997 { 6 } else { 1 };
    }
}

fn eval_koi(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let (t, a) = (cx.t, cx.a);
    for k in 0..3 {
        let f = &KOI[k];
        let ang0 = t * f[4] + f[5];
        let ccx = a * f[0] + f[2] * ang0.cos();
        let ccy = f[1] + f[3] * ang0.sin();
        let dx = x - ccx;
        let dy = y - ccy;
        let l = f[6];
        if dx * dx + dy * dy > l * l * 0.36 {
            continue;
        }
        let ang = (f[3] * ang0.cos() * f[4]).atan2(-f[2] * ang0.sin() * f[4]);
        let (ca, sa) = (ang.cos(), ang.sin());
        let u = (dx * ca + dy * sa) / (l * 0.5);
        let mut v = (-dx * sa + dy * ca) / (l * 0.5);
        v -= (u * 2.4 + t * 4.2 + k as f64).sin() * 0.065 * (1.0 - u);
        let pat = f[7] as usize;
        if u > -0.72 && u < 1.0 {
            let q = (u - 0.18) / 0.86;
            let w = 0.32 * (1.0 - q * q).max(0.0).powf(0.6);
            if v.abs() < w {
                o.t = true;
                let slot = if noise(u * 2.6 + k as f64 * 9.0, v * 5.0 + k as f64 * 3.0) > 0.56 { 1 } else { 0 };
                o.c = KOIP[pat][slot];
                return;
            }
            if u > 0.2 && u < 0.5 && v.abs() < w + 0.12 {
                o.v = 0.6;
                o.c = KOIP[pat][0];
                return;
            }
        }
        if u <= -0.6 && u > -1.2 && v.abs() < 0.04 + (-0.6 - u) * 0.6 {
            o.v = 0.8;
            o.c = KOIP[pat][0];
            return;
        }
        if v.abs() < 0.5 && u < 1.1 {
            o.v = 0.12;
            o.c = 8;
        }
    }
    for (k, p) in LILY.iter().enumerate() {
        let dx = x - a * p[0];
        let dy = y - p[1] - 0.004 * (t * 0.5 + k as f64).sin();
        let r = p[2];
        let d = (dx * dx + dy * dy).sqrt();
        if d > r {
            continue;
        }
        let aa = wrap(dy.atan2(dx) - p[3], std::f64::consts::PI * 2.0);
        if aa < 0.5 && d > r * 0.15 {
            continue;
        }
        if p[4] != 0.0 && d < r * 0.34 {
            o.t = true;
            o.c = 7;
            return;
        }
        o.t = true;
        o.c = if d > r * 0.82 || (aa * 4.0).sin().abs() < 0.08 { 6 } else { 5 };
        return;
    }
    for k in 0..4 {
        let cyc = t * 0.16 + k as f64 * 0.27;
        let p = wrap(cyc, 1.0);
        let n = cyc.floor() as i32;
        let d = ((x - a * hash(k, n + 11)).powi(2) + ((y - 0.15 - 0.7 * hash(k, n + 12)) * 1.8).powi(2)).sqrt();
        if (d - p * 0.2).abs() < 0.008 {
            o.v = (1.0 - p) * 0.9;
            o.c = 0;
            return;
        }
    }
    let wn = noise(x * 2.6 + t * 0.04, y * 5.5 - t * 0.02) * 7.0;
    let wl = (wn - wn.round()).abs();
    if wl < 0.04 && hash(i, j >> 1) > 0.5 {
        o.g = 14;
        o.c = 8;
        o.v = 0.45;
    }
}

fn eval_jelly(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let (t, a) = (cx.t, cx.a);
    for (k, jj) in JELLY.iter().enumerate() {
        let kf = k as f64;
        let s = jj[2];
        let ccx = a * jj[0] + 0.03 * (t * 0.17 + kf * 2.0).sin();
        let ccy = wrap(jj[1] - t * 0.011 * (1.0 + kf * 0.15), 1.6) - 0.25;
        let dx = x - ccx;
        if dx.abs() > s * 0.75 {
            continue;
        }
        let dy = y - ccy;
        if dy < -s * 0.6 || dy > s * 1.9 {
            continue;
        }
        let u = dx / s;
        let v = dy / s;
        let p = 0.5 + 0.5 * (t * 1.7 + kf * 2.3).sin();
        let rx = 0.48 * (1.0 + 0.1 * p);
        let ry = 0.52 * (1.0 - 0.12 * p);
        let col = jj[3] as usize;
        if v < 0.06 {
            let e = (u / rx).powi(2) + ((v - 0.06) / ry).powi(2);
            if e < 1.0 {
                o.t = true;
                o.c = if e < 0.28 { 3 } else { col };
                return;
            }
            if e < 1.7 {
                o.v = (1.7 - e) * 0.7;
                o.c = col;
                return;
            }
            continue;
        }
        if v < 0.14 && u.abs() < rx * (1.0 - (v - 0.06) * 2.0) {
            o.v = 0.9;
            o.c = col;
            o.g = 12;
            return;
        }
        let arm = (v * 6.0 - t * 1.6 + kf).sin() * 0.05;
        if v < 0.85 && (u - arm).abs() < 0.07 * (1.0 - v) + cx.cw / s * 0.4 {
            o.v = 0.9 - 0.5 * v;
            o.c = 3;
            return;
        }
        for n in 0..6 {
            let u0 = -0.4 + n as f64 * 0.16;
            let len = 1.2 + 0.5 * hash(k as i32, n);
            if v > len {
                continue;
            }
            let w = (v * 8.0 - t * 2.1 + n as f64 * 1.3 + kf).sin() * 0.08 * v;
            if (u - u0 - w).abs() < cx.cw / s * 0.55 {
                o.v = (1.0 - v / len) * 0.85 + 0.15;
                o.c = col;
                o.g = if hash(n, j) > 0.55 { 16 } else { -1 };
                return;
            }
        }
    }
    let jj = j - ((t * (0.8 + hash(i, 0) * 1.4) + hash(i, 1) * 40.0).floor() as i32);
    if hash(i, jj) > 0.98 {
        o.v = 0.35;
        o.c = 4;
        o.g = 1;
    } else if hash(i, j) > 0.994 {
        o.v = 0.2;
        o.c = 5;
    }
}

fn eval_sakura(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let a = cx.a;
    for k in 0..44 {
        if (x - cx.px[k]).abs() < cx.cw * 0.5 && (y - cx.py[k]).abs() < cx.ch * 0.5 {
            if cx.pz[k] < 0.0 {
                o.t = true;
                o.c = 1;
            } else {
                o.g = cx.pz[k] as i32;
                o.c = 4;
                o.v = 1.0;
            }
            return;
        }
    }
    if branch(cx, x, y, o, true) || branch(cx, x, y, o, false) {
        return;
    }
    let near = 0.87 + 0.04 * (x * 3.4 + 2.0).sin() + 0.02 * noise(x * 6.0, 4.0);
    let far = 0.78 + 0.06 * (x * 2.1 + 1.0).sin() + 0.04 * noise(x * 4.0, 3.0);
    if y > near {
        o.t = true;
        o.c = 7;
        return;
    }
    if y > far {
        o.t = true;
        o.c = 5;
        return;
    }
    let _ = (a, i, j);
    if hash(i, j) > 0.992 {
        o.v = 0.4;
        o.c = 6;
        o.g = 1;
    }
}

fn eval_fireflies(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let (t, a) = (cx.t, cx.a);
    let mut best = 0.0f64;
    for k in 0..30 {
        let dx = x - cx.px[k];
        if dx > 0.08 || dx < -0.08 {
            continue;
        }
        let dy = y - cx.py[k];
        if dy > 0.08 || dy < -0.08 {
            continue;
        }
        let gl = cx.pz[k];
        if gl < 0.04 {
            continue;
        }
        let d = (dx * dx + dy * dy).sqrt();
        if d < cx.ch * 0.5 {
            o.t = gl > 0.3;
            o.c = 0;
            o.v = gl;
            o.g = if o.t { -1 } else { 19 };
            return;
        }
        if d < 0.075 {
            best = best.max(gl * (1.0 - d / 0.075).powi(2));
        }
    }
    if best > 0.05 {
        o.v = (best * 1.2).min(0.55);
        o.c = if best > 0.3 { 1 } else { 2 };
        o.g = if best > 0.3 {
            -1
        } else if hash(i, j) > 0.5 {
            1
        } else {
            2
        };
        return;
    }
    for (k, tr) in FTREES.iter().enumerate() {
        let dx = x - a * tr[0];
        let r = tr[2];
        if dx.abs() > r * 1.1 {
            continue;
        }
        if dx.abs() < r * 0.1 && y > tr[1] + r {
            o.t = true;
            o.c = 3;
            return;
        }
        let e = (dx / r).powi(2) + ((y - tr[1] - r * 0.6) / (r * 1.7)).powi(2);
        if e < 1.0 && fbm(x * 8.0 + k as f64, y * 8.0) > 0.3 + e * 0.25 {
            o.t = true;
            o.c = if e > 0.6 { 4 } else { 3 };
            return;
        }
    }
    let hill = 0.82 - 0.08 * fbm(x * 3.5, 2.3);
    if y > hill {
        if y < hill + 0.035 {
            let h = hash(i, j);
            let lean = (t * 0.8 + x * 6.0).sin();
            if h < 0.35 {
                return;
            }
            o.v = 0.75;
            o.c = 5;
            o.g = if h > 0.8 {
                20
            } else if lean > 0.3 {
                17
            } else if lean < -0.3 {
                18
            } else {
                16
            };
            return;
        }
        o.t = true;
        o.c = if y > 0.93 { 3 } else { 4 };
        return;
    }
    if y > 0.45 && noise(x * 3.0 + t * 0.03, y * 4.0) > 0.7 {
        o.v = 0.2;
        o.c = 6;
    }
}

fn eval_dunes(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let (t, a) = (cx.t, cx.a);
    let (ny, np) = dune_y(x, 0);
    let (my, mp) = dune_y(x, 1);
    let (fy, fp) = dune_y(x, 2);
    let (l, top, p) = if y > ny {
        (0i32, ny, np)
    } else if y > my {
        (1, my, mp)
    } else if y > fy {
        (2, fy, fp)
    } else {
        (-1, 0.0, 0.0)
    };
    if l >= 0 {
        let lu = l as usize;
        let depth = y - top;
        let lit = depth < slip(p, lu);
        let k = match l {
            0 => 1.0,
            1 => 0.75,
            _ => 0.5,
        };
        if depth < cx.ch * 0.9 {
            o.g = 3;
            o.c = if lit { 0 } else if l == 2 { 10 } else { 2 };
            o.v = k;
            return;
        }
        if l == 0 && hash(i + (t * 7.0).floor() as i32, j) > 0.99 {
            o.g = 1;
            o.c = 2;
            o.v = 0.9;
            return;
        }
        let rip = (x * 38.0 + depth * (if lit { 120.0 } else { 160.0 }) + 2.0 * noise(x * 6.0, y * 6.0 + l as f64)).sin();
        if rip > 0.55 {
            o.g = 14;
            o.c = if lit { 2 } else { 3 };
            o.v = (if lit { 0.7 } else { 0.4 }) * k * (rip - 0.4);
        }
        return;
    }
    let dx = x - (a - 0.36);
    let dy = y - 0.6;
    let r = 0.2;
    let d = (dx * dx + dy * dy).sqrt();
    if d < r {
        o.t = true;
        o.c = if dy < -0.1 { 0 } else if dy < 0.03 { 9 } else { 1 };
        return;
    }
    if d < r * 1.9 && hash(i, j) > 0.25 {
        let hh = 1.0 - (d - r) / (r * 0.9);
        o.v = hh * hh * 0.75;
        o.c = 8;
        return;
    }
    let h = hash(i, j);
    if y < 0.4 && h > 0.986 {
        o.v = (if h > 0.997 { 0.9 } else { 0.4 }) * (1.0 - y * 1.6) * (0.6 + 0.4 * (t * 1.5 + h * 60.0).sin());
        o.c = 6;
        o.g = if h > 0.997 { 6 } else { 1 };
    }
}

fn eval_rain(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let (t, a) = (cx.t, cx.a);
    if hash(i, 9) > 0.42 {
        for k in 0..2 {
            let d = wrap(t * (0.9 + 0.5 * hash(i, k + 2)) + hash(i, k + 4) * 3.0, 1.35) - 0.15 - y;
            if d > 0.0 && d < 0.08 {
                o.v = 0.3 + 0.55 * (1.0 - d / 0.08);
                o.c = 0;
                o.g = if d < 0.025 { 16 } else { -1 };
                return;
            }
        }
    }
    if y > 0.9 {
        for k in 0..4 {
            let cyc = t * 0.7 + k as f64 * 0.25;
            let p = wrap(cyc, 1.0);
            let d = ((x - a * hash(k, cyc.floor() as i32)).powi(2) + ((y - 0.95) * 4.0).powi(2)).sqrt();
            if (d - p * 0.09).abs() < 0.009 {
                o.v = (1.0 - p) * 0.85;
                o.c = 5;
                o.g = 14;
                return;
            }
        }
        let b = (x / 0.085).floor() as i32;
        if hash(b, 3) > 0.45 && noise(x * 30.0, y * 20.0 + t) > 0.58 {
            o.v = 0.45;
            o.c = if hash(b, 4) > 0.5 { 3 } else { 4 };
            o.g = 16;
        }
        return;
    }
    let b = (x / 0.085).floor() as i32;
    let top = 0.9 - (0.14 + 0.46 * hash(b, 1)) * (0.3 + 0.7 * ((x - a / 2.0).abs() / (a * 0.5)).min(1.0));
    if y > top {
        o.t = true;
        o.c = if b % 2 != 0 { 1 } else { 2 };
        if hash(b, 5) > 0.82 && y > top + 0.05 && y < top + 0.2 && ((x / 0.085 - b as f64) - 0.5).abs() < 0.22 {
            o.c = if (t * 9.0).sin() > -0.8 { 8 } else { 2 };
            return;
        }
        if i % 3 == 1 && j % 2 == 0 && y > top + 0.03 && hash(i, j) > 0.45 {
            o.c = if hash(i, j + (t * 0.15).floor() as i32) > 0.93 {
                2
            } else if hash(i, 7) > 0.66 {
                7
            } else if hash(i, 7) > 0.33 {
                3
            } else {
                4
            };
        }
        return;
    }
    if hash(i, j) > 0.993 {
        o.v = 0.25;
        o.c = 6;
        o.g = 1;
    }
}

fn eval_snow(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let (t, a) = (cx.t, cx.a);
    for k in 0..64 {
        if (x - cx.px[k]).abs() < cx.cw * 0.55 && (y - cx.py[k]).abs() < cx.ch * 0.5 {
            let z = cx.pz[k];
            if z > 0.62 {
                o.t = true;
                o.c = 0;
            } else {
                o.g = if z > 0.4 { 6 } else { 1 };
                o.c = 0;
                o.v = 1.0;
            }
            return;
        }
    }
    for p in PINES.iter() {
        let h = p[2];
        let q = (y - p[1] + h) / h;
        if !(0.0..=1.0).contains(&q) {
            continue;
        }
        let dx = x - if p[0] < 0.0 { a + p[0] } else { p[0] };
        if q > 0.86 {
            if dx.abs() < h * 0.045 {
                o.t = true;
                o.c = 7;
                return;
            }
            continue;
        }
        let tier = (q * 4.2) % 1.0;
        let hw = h * 0.36 * (q * 0.75 + 0.25) * (0.62 + 0.38 * tier);
        if dx.abs() < hw {
            o.t = true;
            o.c = if tier < 0.2 || (dx.abs() > hw - 0.01 && tier < 0.4) {
                3
            } else if dx < 0.0 {
                2
            } else {
                1
            };
            return;
        }
    }
    {
        let dx = x - 0.21;
        let base = 0.935;
        if dx.abs() < 0.07 && y < base && y > base - 0.1 {
            let ry = base - 0.065 - (0.07 - dx.abs()) * 0.5;
            if y < ry {
                if y > ry - 0.03 {
                    o.t = true;
                    o.c = 3;
                    return;
                }
            } else {
                o.t = true;
                o.c = if (dx - 0.025).abs() < 0.012 && y > base - 0.055 && y < base - 0.025 { 8 } else { 7 };
                return;
            }
        }
    }
    if y > 0.93 + 0.015 * (x * 3.0).sin() {
        o.t = true;
        o.c = if noise(x * 20.0, y * 20.0) > 0.6 { 5 } else { 4 };
        return;
    }
    let m = 0.7 - 0.2 * tri(x * 1.1 + 0.35) - 0.08 * tri(x * 2.9 + 0.1) - 0.02 * fbm(x * 8.0, 1.0);
    if y > m {
        o.t = true;
        o.c = if y < m + 0.05 + 0.03 * noise(x * 20.0, 3.0) { 9 } else { 6 };
        return;
    }
    let _ = (t, i, j);
}

fn eval_galaxy(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let (t, a) = (cx.t, cx.a);
    let cyc = (t / 7.0).floor();
    let p = (t / 7.0 - cyc) * 2.5;
    let ci = cyc as i32;
    if p < 1.0 {
        let sx = hash(ci, 1) * a * 0.8;
        let sy = 0.05 + 0.2 * hash(ci, 2);
        let hx = sx + p * 0.6;
        let back = hx - x;
        if x > sx && back > 0.0 && back < 0.18 && (y - sy - (x - sx) * 0.5).abs() < cx.ch * 0.5 {
            o.v = 1.0 - back / 0.18;
            o.c = 6;
            o.g = if back < cx.cw { 5 } else { 18 };
            return;
        }
    }
    let dx = x - (a - 0.36);
    let dy = y - 0.42;
    let rx = dx * 0.94 + dy * 0.34;
    let ry = (dy * 0.94 - dx * 0.34) * 2.6;
    let r = (rx * rx + ry * ry).sqrt();
    if r < 0.5 {
        let arm = 0.5 + 0.5 * (2.0 * (ry.atan2(rx) - (r + 0.01).ln() * 2.6 - t * 0.04)).cos();
        let core = (-r / 0.05).exp();
        if core > 0.5 {
            o.t = true;
            o.c = 0;
            return;
        }
        let v = core * 1.6 + arm.powf(2.5) * (-r / 0.26).exp() * (0.9 + 1.2 * fbm(x * 14.0, y * 14.0));
        if v > 0.1 {
            o.v = v.min(1.0);
            o.c = if core > 0.15 {
                7
            } else if r < 0.12 || hash(i, j) > 0.8 {
                1
            } else {
                2
            };
            return;
        }
    }
    let m = fbm(x * 2.4 + t * 0.006, y * 2.4) - 0.36 - 0.3 * (x / (a * 0.4)).hypot((1.0 - y) / 0.6);
    if m > 0.0 {
        o.v = (m * 2.0).min(0.4);
        o.c = if noise(x * 3.0, y * 3.0) > 0.5 { 4 } else { 5 };
        o.g = if m > 0.12 { 2 } else { 1 };
        return;
    }
    let fd = ((x - 0.25) / 0.06).hypot((y - 0.2) / 0.02);
    if fd < 1.0 {
        o.v = (1.0 - fd) * 0.6;
        o.c = 3;
        return;
    }
    let h = hash(i, j);
    if h > 0.985 {
        o.v = if h > 0.997 { 0.9 } else { 0.3 + 0.2 * (t * (1.0 + h * 3.0) + h * 90.0).sin() + 0.2 };
        o.c = if h > 0.993 { 7 } else { 6 };
        o.g = if h > 0.997 { 5 } else { 1 };
    }
}

fn eval_code(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let t = cx.t;
    if hash(i, 9) > 0.3 {
        for k in 0..2 {
            let len = 0.25 + 0.35 * hash(i, k + 5);
            let d = wrap(t * (0.12 + 0.22 * hash(i, k + 2)) + hash(i, k + 4) * 3.0, 1.6) - 0.3 - y;
            if d > 0.0 && d < len {
                let q = d / len;
                o.v = 1.0 - q * 0.85;
                o.c = if d < cx.ch {
                    0
                } else if q < 0.3 {
                    1
                } else {
                    2
                };
                let rate = 2.0 + 6.0 * hash(j, i);
                let jj = j + (t * rate).floor() as i32;
                o.g = 3 + (hash(i, jj) * 19.0).floor() as i32;
                return;
            }
        }
    }
    if hash(i, j) > 0.975 {
        o.v = 0.2;
        o.c = 3;
        o.g = 3 + (hash(j, i) * 19.0).floor() as i32;
    }
    let _ = x;
}

fn eval_matrix(cx: &Ctx, x: f64, y: f64, o: &mut Cell, i: i32, j: i32) {
    let t = cx.t;
    let h1 = hash(i, 11);
    let spd1 = 0.35 + 0.55 * h1;
    let len1 = 0.16 + 0.28 * hash(i, 23);
    let head1 = wrap(hash(i, 37) + t * spd1, 1.35) - 0.15;
    let d1 = head1 - y;
    if d1 >= 0.0 && d1 < len1 {
        let k = 1.0 - d1 / len1;
        o.v = 0.22 + 0.78 * k * k;
        o.c = if d1 < 0.024 {
            0
        } else if k > 0.65 {
            1
        } else if k > 0.35 {
            2
        } else {
            3
        };
        o.g = if d1 < 0.024 {
            (hash(i, j + (t * 14.0).floor() as i32) * 10.0).floor() as i32 + 2
        } else {
            -1
        };
        return;
    }
    let h2 = hash(i + 97, 53);
    let spd2 = 0.18 + 0.26 * h2;
    let len2 = 0.14 + 0.22 * hash(i + 97, 71);
    let head2 = wrap(hash(i + 97, 89) + t * spd2, 1.35) - 0.15;
    let d2 = head2 - y;
    if d2 >= 0.0 && d2 < len2 {
        let k = 1.0 - d2 / len2;
        o.v = 0.12 + 0.42 * k;
        o.c = if k > 0.5 { 3 } else { 4 };
    }
    let _ = x;
}

// ---------------------------------------------------------------------------------------------
// Glyph masks

struct Mask {
    w: usize,
    h: usize,
    data: Vec<u8>,
}

fn copy_from_set(set: &font_data::MaskSet, glyph: usize, w: usize, h: usize, out: &mut [u8]) {
    let off = glyph * set.w * set.h;
    let src = &set.data[off..off + set.w * set.h];
    for y in 0..h {
        for x in 0..w {
            let sx = (x * set.w) / w;
            let sy = (y * set.h) / h;
            out[y * w + x] = src[sy * set.w + sx];
        }
    }
}

fn build_procedural(style: Style, w: usize, h: usize) -> Vec<u8> {
    let mut data = vec![0u8; 24 * w * h];
    let put = |data: &mut Vec<u8>, glyph: usize, x: usize, y: usize| {
        data[glyph * w * h + y * w + x] = 1;
    };
    match style {
        Style::Braille => {
            // 0..=7: progressively filled braille cells; 8..=11: blocks.
            let dots: [u8; 8] = [0x01, 0x03, 0x07, 0x0F, 0x1F, 0x3F, 0x7F, 0xFF];
            let r = (w as f64 * 0.17).max(1.0);
            let cx = [w as f64 * 0.26, w as f64 * 0.74];
            let cy = [h as f64 * 0.125, h as f64 * 0.375, h as f64 * 0.625, h as f64 * 0.875];
            for (gi, bits) in dots.iter().enumerate() {
                let g = gi + 1;
                for y in 0..h {
                    for x in 0..w {
                        let px = x as f64 + 0.5;
                        let py = y as f64 + 0.5;
                        for (col, cxx) in cx.iter().enumerate() {
                            for (row, cyy) in cy.iter().enumerate() {
                                let bit = match (col, row) {
                                    (0, 0) => 0x01,
                                    (0, 1) => 0x02,
                                    (0, 2) => 0x04,
                                    (1, 0) => 0x08,
                                    (1, 1) => 0x10,
                                    (1, 2) => 0x20,
                                    (0, 3) => 0x40,
                                    _ => 0x80,
                                };
                                if bits & bit != 0 && (px - cxx).powi(2) + (py - cyy).powi(2) <= r * r {
                                    put(&mut data, g, x, y);
                                }
                            }
                        }
                    }
                }
            }
            for y in 0..h {
                for x in 0..w {
                    if x < w * 3 / 4 {
                        put(&mut data, 9, x, y);
                    }
                    if x < w * 7 / 8 {
                        put(&mut data, 10, x, y);
                    }
                    put(&mut data, 11, x, y);
                }
            }
        }
        Style::Blocks => {
            for y in 0..h {
                for x in 0..w {
                    if (x, y) == (w / 2, h / 2) || (w > 4 && (x, y) == (w / 2 - 1, h / 2)) {
                        put(&mut data, 1, x, y);
                    }
                    if (x as i32 - w as i32 / 2).abs() <= 1 && (y as i32 - h as i32 / 2).abs() <= 1 && w > 5 {
                        put(&mut data, 2, x, y);
                    }
                    if x % 2 == 0 && y % 2 == 0 {
                        put(&mut data, 3, x, y);
                    }
                    if (x + y) % 2 == 0 {
                        put(&mut data, 4, x, y);
                    }
                    if !(x % 2 == 0 && y % 2 == 0) {
                        put(&mut data, 5, x, y);
                    }
                    put(&mut data, 6, x, y);
                    if y < h / 2 {
                        put(&mut data, 7, x, y);
                    }
                    if y >= h / 2 {
                        put(&mut data, 8, x, y);
                    }
                    if x < w / 2 {
                        put(&mut data, 9, x, y);
                    }
                    if x >= w / 2 {
                        put(&mut data, 10, x, y);
                    }
                    put(&mut data, 11, x, y);
                }
            }
        }
        _ => {}
    }
    data
}

fn build_masks(style: Style, density: Density) -> Mask {
    let d = density.index();
    let (w, h) = density.cell();
    let mut data = match style {
        Style::Ascii => {
            let set = &font_data::ASCII_MASKS[d];
            set.data.to_vec()
        }
        Style::Katakana => {
            let set = &font_data::KATAKANA_MASKS[d];
            set.data.to_vec()
        }
        Style::Braille | Style::Blocks => {
            let mut v = build_procedural(style, w, h);
            // Special glyphs (12..24) are the same ASCII characters in every style.
            let set = &font_data::ASCII_MASKS[d];
            for g in 12..24 {
                let mut tmp = vec![0u8; w * h];
                copy_from_set(set, g, w, h, &mut tmp);
                v[g * w * h..(g + 1) * w * h].copy_from_slice(&tmp);
            }
            v
        }
    };
    if data.len() != 24 * w * h {
        data.resize(24 * w * h, 0);
    }
    Mask { w, h, data }
}

// ---------------------------------------------------------------------------------------------
// Colors / background rasterization

fn parse_hex(hex: &str) -> [u8; 4] {
    let s = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    let byte = |i: usize| u8::from_str_radix(s.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    let a = if s.len() >= 8 { byte(6) } else { 255 };
    [byte(0), byte(2), byte(4), a]
}

#[inline]
fn put_rgb(out: &mut [u8], idx: usize, rgb: [u8; 3], a: f32) {
    if a <= 0.0 {
        return;
    }
    if a >= 1.0 {
        out[idx] = rgb[0];
        out[idx + 1] = rgb[1];
        out[idx + 2] = rgb[2];
        return;
    }
    let inv = 1.0 - a;
    out[idx] = (rgb[0] as f32 * a + out[idx] as f32 * inv).round() as u8;
    out[idx + 1] = (rgb[1] as f32 * a + out[idx + 1] as f32 * inv).round() as u8;
    out[idx + 2] = (rgb[2] as f32 * a + out[idx + 2] as f32 * inv).round() as u8;
}

fn sample_stops(stops: &[BgStop], f: f32) -> [u8; 3] {
    if stops.is_empty() {
        return [0, 0, 0];
    }
    if f <= stops[0].0 {
        let c = parse_hex(stops[0].1);
        return [c[0], c[1], c[2]];
    }
    for w in stops.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if f <= b.0 {
            let t = ((f - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0);
            let ca = parse_hex(a.1);
            let cb = parse_hex(b.1);
            return [
                (ca[0] as f32 + (cb[0] as f32 - ca[0] as f32) * t).round() as u8,
                (ca[1] as f32 + (cb[1] as f32 - ca[1] as f32) * t).round() as u8,
                (ca[2] as f32 + (cb[2] as f32 - ca[2] as f32) * t).round() as u8,
            ];
        }
    }
    let c = parse_hex(stops[stops.len() - 1].1);
    [c[0], c[1], c[2]]
}

fn render_bg(th: &Theme, w: usize, h: usize, aw: usize, ah: usize) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 4];
    // 1. Vertical gradient.
    let mut row_cols: Vec<[u8; 3]> = Vec::with_capacity(h);
    for y in 0..h {
        row_cols.push(sample_stops(th.bg.stops, y as f32 / h as f32));
    }
    for y in 0..h {
        let c = row_cols[y];
        for x in 0..w {
            let idx = (y * w + x) * 4;
            out[idx] = c[0];
            out[idx + 1] = c[1];
            out[idx + 2] = c[2];
            out[idx + 3] = 255;
        }
    }
    // 2. Radial glows.
    for g in th.bg.glows {
        let gx = match g.x {
            GlowX::W(f) => f as f64 * w as f64,
            GlowX::H(f) => f as f64 * h as f64,
            GlowX::RightSubH(f) => w as f64 - f as f64 * h as f64,
        };
        let gy = g.y as f64 * h as f64;
        let r = g.r as f64 * h as f64;
        let col = parse_hex(g.color);
        if r <= 0.5 {
            continue;
        }
        let x0 = ((gx - r).floor() as i64).max(0) as usize;
        let x1 = ((gx + r).ceil() as i64).min(w as i64 - 1).max(-1);
        let y0 = ((gy - r).floor() as i64).max(0) as usize;
        let y1 = ((gy + r).ceil() as i64).min(h as i64 - 1).max(-1);
        if x1 < 0 || y1 < 0 {
            continue;
        }
        let x1 = x1 as usize;
        let y1 = y1 as usize;
        if x0 > x1 || y0 > y1 {
            continue;
        }
        let rgb = [col[0], col[1], col[2]];
        let ga = col[3] as f64 / 255.0;
        for y in y0..=y1 {
            let dy = y as f64 - gy;
            for x in x0..=x1 {
                let dx = x as f64 - gx;
                let d = (dx * dx + dy * dy).sqrt();
                if d < r {
                    let a = (ga * (1.0 - d / r)) as f32;
                    put_rgb(&mut out, (y * w + x) * 4, rgb, a);
                }
            }
        }
    }
    // 3. Dune silhouettes (the dunes scene caches its static layers in the background).
    if th.bg.dunes {
        let sil: Vec<[u8; 3]> = DUNE_COLORS.iter().map(|c| {
            let p = parse_hex(c.0);
            [p[0], p[1], p[2]]
        }).collect();
        let lit: Vec<[u8; 3]> = DUNE_COLORS.iter().map(|c| {
            let p = parse_hex(c.1);
            [p[0], p[1], p[2]]
        }).collect();
        for l in (0..3).rev() {
            for x in 0..w {
                let (top, p) = dune_y(x as f64 / h as f64, l);
                let sl = slip(p, l);
                let y_start = ((top * h as f64).floor() as i64).max(0) as usize;
                if y_start >= h {
                    continue;
                }
                let y_slip_end = (((top + sl) * h as f64).ceil() as i64).clamp(0, h as i64) as usize;
                for y in y_start..h {
                    let idx = (y * w + x) * 4;
                    let c = if y < y_slip_end { lit[l] } else { sil[l] };
                    out[idx] = c[0];
                    out[idx + 1] = c[1];
                    out[idx + 2] = c[2];
                }
            }
        }
    }
    // 4. Side light bands.
    let beam = parse_hex(th.beam);
    let beam_rgb = [beam[0], beam[1], beam[2]];
    let ba = if th.light { 0.3 } else { 0.16 } as f32;
    for (x0, bw) in [(0.0 - w as f64 * 0.1, w as f64 * 0.28), (w as f64 * 0.82, w as f64 * 0.28)] {
        let xs = (x0.floor() as i64).max(0) as usize;
        let xe = ((x0 + bw).ceil() as i64).min(w as i64).max(0) as usize;
        for x in xs..xe {
            let u = ((x as f64 - x0) / bw) as f32;
            let a = if u <= 0.4 {
                ba * (u / 0.4)
            } else if u <= 0.6 {
                ba
            } else {
                ba * (1.0 - (u - 0.6) / 0.4).max(0.0)
            };
            if a <= 0.0 {
                continue;
            }
            for y in 0..h {
                put_rgb(&mut out, (y * w + x) * 4, beam_rgb, a);
            }
        }
    }
    // 5. Faint character grid, stronger toward the edges.
    if ah >= 8 {
        const WHITE: [u8; 3] = [255, 255, 255];
        let grid = if th.light { WHITE } else { beam_rgb };
        let half = w as f32 / 2.0;
        for x in (0..w).step_by(aw.max(1)) {
            let edge = ((x as f32 - half).abs() / half).min(1.0);
            let a = 0.025 + 0.06 * edge * edge;
            for y in 0..h {
                put_rgb(&mut out, (y * w + x) * 4, grid, a);
            }
        }
        for y in (0..h).step_by(ah.max(1)) {
            for x in 0..w {
                put_rgb(&mut out, (y * w + x) * 4, grid, 0.022);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Custom background sampling

fn sample_custom(sw: u32, sh: u32, rgba: &[u8], cols: usize, rows: usize, cell_aspect: f64) -> CustomBuf {
    let mut lum = vec![0.0f32; cols * rows];
    let mut idx = vec![0u8; cols * rows];
    if sw == 0 || sh == 0 || rgba.len() < (sw as usize) * (sh as usize) * 4 {
        return CustomBuf { cols, rows, lum, idx };
    }
    let target_aspect = cols as f64 * cell_aspect / rows as f64;
    let src_aspect = sw as f64 / sh as f64;
    let (sx, sy, cw, ch) = if src_aspect > target_aspect {
        let cw = sh as f64 * target_aspect;
        ((sw as f64 - cw) / 2.0, 0.0, cw, sh as f64)
    } else {
        let ch = sw as f64 / target_aspect;
        (0.0, (sh as f64 - ch) / 2.0, sw as f64, ch)
    };
    let swi = sw as usize;
    let shi = sh as usize;
    for row in 0..rows {
        let y0 = sy + ch * row as f64 / rows as f64;
        let y1 = sy + ch * (row + 1) as f64 / rows as f64;
        let iy0 = (y0.floor() as isize).clamp(0, shi as isize - 1) as usize;
        let iy1 = (y1.ceil() as isize).clamp(iy0 as isize + 1, shi as isize) as usize;
        for col in 0..cols {
            let x0 = sx + cw * col as f64 / cols as f64;
            let x1 = sx + cw * (col + 1) as f64 / cols as f64;
            let ix0 = (x0.floor() as isize).clamp(0, swi as isize - 1) as usize;
            let ix1 = (x1.ceil() as isize).clamp(ix0 as isize + 1, swi as isize) as usize;
            let (mut sr, mut sg, mut sb, mut n) = (0u64, 0u64, 0u64, 0u64);
            for yy in iy0..iy1 {
                for xx in ix0..ix1 {
                    let o = (yy * swi + xx) * 4;
                    sr += rgba[o] as u64;
                    sg += rgba[o + 1] as u64;
                    sb += rgba[o + 2] as u64;
                    n += 1;
                }
            }
            let p = row * cols + col;
            if n == 0 {
                continue;
            }
            let r = (sr / n) as f32;
            let g = (sg / n) as f32;
            let b = (sb / n) as f32;
            let lv = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0;
            lum[p] = (lv * 1.12).clamp(0.08, 1.0);
            let mut best = 0usize;
            let mut bd = f32::MAX;
            for (k, c) in CUSTOM_PAL.iter().enumerate() {
                let dr = r - c[0] as f32;
                let dg = g - c[1] as f32;
                let db = b - c[2] as f32;
                let d = dr * dr + dg * dg + db * db;
                if d < bd {
                    bd = d;
                    best = k;
                }
            }
            idx[p] = best as u8;
        }
    }
    CustomBuf { cols, rows, lum, idx }
}

// ---------------------------------------------------------------------------------------------
// Engine

pub struct TickCfg<'a> {
    pub theme: &'a str,
    pub style: &'a str,
    pub density: &'a str,
    pub speed: u8,
    pub paused: bool,
}

pub struct Ascii {
    pub pixels: Pixels,
    view_w: u32,
    view_h: u32,
    clock: f64,
    last_now: f64,
    last_frame_at: f64,
    rendered: bool,
    rendered_key: String,
    bg: Vec<u8>,
    bg_key: String,
    frame: Vec<u8>,
    masks: Option<Mask>,
    masks_key: String,
    px: [f64; 64],
    py: [f64; 64],
    pz: [f64; 64],
    flowers_r: Vec<[f64; 5]>,
    flowers_l: Vec<[f64; 5]>,
    custom_src: Option<(u32, u32, Vec<u8>)>,
    custom_buf: Option<CustomBuf>,
    custom_dirty: bool,
}

impl Default for Ascii {
    fn default() -> Self {
        Self::new()
    }
}

impl Ascii {
    pub fn new() -> Self {
        Self {
            pixels: Pixels::new(),
            view_w: 1280,
            view_h: 800,
            clock: 0.0,
            last_now: 0.0,
            last_frame_at: f64::NEG_INFINITY,
            rendered: false,
            rendered_key: String::new(),
            bg: Vec::new(),
            bg_key: String::new(),
            frame: Vec::new(),
            masks: None,
            masks_key: String::new(),
            px: [0.0; 64],
            py: [0.0; 64],
            pz: [0.0; 64],
            flowers_r: build_branch_flowers(true),
            flowers_l: build_branch_flowers(false),
            custom_src: None,
            custom_buf: None,
            custom_dirty: true,
        }
    }

    pub fn set_view_size(&mut self, w: f32, h: f32) -> bool {
        if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
            return false;
        }
        let nw = (w.round() as u32).clamp(320, 3840);
        let nh = (h.round() as u32).clamp(200, 2160);
        if nw == self.view_w && nh == self.view_h {
            return false;
        }
        self.view_w = nw;
        self.view_h = nh;
        self.rendered = false;
        true
    }

    /// The user's background image changed: re-sample it on the next custom render.
    pub fn clear_bg_cache(&mut self) {
        self.custom_src = None;
        self.custom_buf = None;
        self.custom_dirty = true;
        self.rendered = false;
    }

    pub fn tick(&mut self, cfg: &TickCfg, now: f64, bg_image: Option<&rune::Image>, tx: &mut Tx) {
        let Some(th) = theme(cfg.theme) else {
            self.last_now = 0.0;
            self.rendered = false;
            return;
        };
        let dt = if self.last_now > 0.0 { (now - self.last_now).clamp(0.0, 0.25) } else { 0.0 };
        self.last_now = now;
        if !cfg.paused {
            self.clock += dt * speed_mult(cfg.speed);
        }
        let key = format!("{}|{}|{}|{}x{}", th.id, cfg.style, cfg.density, self.view_w, self.view_h);
        let cfg_changed = !self.rendered || self.rendered_key != key;
        let due = now - self.last_frame_at >= 0.030;
        if cfg_changed || (!cfg.paused && dt > 0.0 && due) {
            self.render(th, Style::parse(cfg.style), Density::parse(cfg.density), bg_image);
            self.rendered = true;
            self.rendered_key = key;
            self.last_frame_at = now;
        }
        if !cfg.paused {
            tx.wake_after(Duration::from_millis(33));
        }
    }

    fn pre_scene(&mut self, scene: Scene, t: f64, a: f64) {
        let (px, py, pz) = (&mut self.px, &mut self.py, &mut self.pz);
        for v in px.iter_mut().chain(py.iter_mut()).chain(pz.iter_mut()) {
            *v = 0.0;
        }
        match scene {
            Scene::Clouds => {
                for b in 0..6 {
                    px[b] = wrap(t * 0.035 + b as f64 * 0.045 + (b % 2) as f64 * 0.02, a + 0.6) - 0.3;
                    py[b] = 0.3 + 0.025 * (b as f64 * 2.3).sin() + 0.006 * (t * 2.0 + b as f64).sin();
                    pz[b] = if (t * 6.0 + b as f64 * 1.7).sin() > 0.0 { 12.0 } else { 13.0 };
                }
                for (k, c) in CLOUDS.iter().enumerate() {
                    px[10 + k] = wrap(a * c[0] + t * c[3], a + 0.8) - 0.4;
                    py[10 + k] = c[1] + 0.006 * (t * 0.3 + k as f64).sin();
                }
            }
            Scene::Sakura => {
                for k in 0..44 {
                    let kf = k as f64;
                    px[k] = wrap(hash(k as i32, 1) * (a + 0.4) + t * 0.035 * (0.6 + hash(k as i32, 2)), a + 0.4) - 0.2 + 0.02 * (t * 1.2 + kf).sin();
                    py[k] = wrap(hash(k as i32, 3) * 1.1 + t * 0.045 * (0.6 + hash(k as i32, 4)), 1.1) - 0.05;
                    pz[k] = if hash(k as i32, 5) > 0.55 {
                        -1.0
                    } else if (t * 3.0 + kf).sin() > 0.0 {
                        6.0
                    } else {
                        15.0
                    };
                }
            }
            Scene::Fireflies => {
                for k in 0..30 {
                    let kf = k as f64;
                    px[k] = hash(k as i32, 1) * a + 0.06 * (t * 0.27 * (1.0 + hash(k as i32, 3)) + kf).sin();
                    py[k] = 0.1 + 0.74 * hash(k as i32, 2) + 0.05 * (t * 0.23 * (1.0 + hash(k as i32, 5)) + kf * 1.7).cos();
                    pz[k] = (0.5 + 0.5 * (t * (0.7 + hash(k as i32, 4) * 0.8) + kf * 3.0).sin()).powf(3.0);
                }
            }
            Scene::Snow => {
                for k in 0..64 {
                    let kf = k as f64;
                    let z = hash(k as i32, 9);
                    px[k] = hash(k as i32, 1) * a + 0.03 * (t * (0.5 + z) + kf).sin();
                    py[k] = wrap(hash(k as i32, 2) + t * (0.025 + 0.05 * z), 1.1) - 0.05;
                    pz[k] = z;
                }
            }
            _ => {}
        }
    }

    fn update_custom(&mut self, cols: usize, rows: usize, cell_aspect: f64, bg_image: Option<&rune::Image>) {
        if self.custom_dirty {
            self.custom_src = bg_image.and_then(|img| img.pixels().to_rgba());
            self.custom_dirty = false;
            self.custom_buf = None;
        }
        let need = match &self.custom_buf {
            Some(b) => b.cols != cols || b.rows != rows,
            None => true,
        };
        if need {
            self.custom_buf = self.custom_src.as_ref().map(|(sw, sh, rgba)| sample_custom(*sw, *sh, rgba, cols, rows, cell_aspect));
        }
    }

    fn render(&mut self, th: &'static Theme, style: Style, density: Density, bg_image: Option<&rune::Image>) {
        let w = self.view_w as usize;
        let h = self.view_h as usize;
        let (aw, ah) = density.cell();
        let mkey = format!("{}|{}", style.id(), density.id());
        if self.masks_key != mkey || self.masks.is_none() {
            self.masks = Some(build_masks(style, density));
            self.masks_key = mkey;
        }
        let bkey = format!("{}|{}x{}|{}x{}", th.id, w, h, aw, ah);
        if self.bg_key != bkey || self.bg.len() != w * h * 4 {
            self.bg = render_bg(th, w, h, aw, ah);
            self.bg_key = bkey;
        }
        let scene = scene_kind(th.id);
        let cols = (w + aw - 1) / aw;
        let rows = (h + ah - 1) / ah;
        if scene == Scene::Custom {
            self.update_custom(cols, rows, aw as f64 / ah as f64, bg_image);
        }
        self.pre_scene(scene, self.clock, w as f64 / h as f64);

        let need = w * h * 4;
        let mut frame = std::mem::take(&mut self.frame);
        if frame.len() != need {
            frame = vec![0u8; need];
        }
        frame.copy_from_slice(&self.bg);

        let pal: Vec<[u8; 3]> = th.pal.iter().map(|c| {
            let p = parse_hex(c);
            [p[0], p[1], p[2]]
        }).collect();
        let ink_p = parse_hex(th.ink);
        let ink = [ink_p[0], ink_p[1], ink_p[2]];
        let ink_a = th.ink_a;
        let t = self.clock;
        let a = w as f64 / h as f64;
        let ocw = aw as f64 / h as f64;
        let och = ah as f64 / h as f64;
        let cx = Ctx {
            t,
            a,
            cw: ocw,
            ch: och,
            px: &self.px,
            py: &self.py,
            pz: &self.pz,
            flowers_r: &self.flowers_r,
            flowers_l: &self.flowers_l,
            custom: self.custom_buf.as_ref(),
        };
        let mask = self.masks.as_ref().expect("masks built");
        let gap = if aw >= 6 { 1usize } else { 0 };
        let phase = (t * 2.2).floor() as i32;
        let phase31 = phase.wrapping_mul(31);
        let mut o = Cell { v: 0.0, c: 0, t: false, g: -1 };
        for j in 0..rows {
            let y = (j as f64 + 0.5) * ah as f64 / h as f64;
            let py0 = j * ah;
            for i in 0..cols {
                let x = (i as f64 + 0.5) * aw as f64 / h as f64;
                o.reset();
                eval(scene, &cx, x, y, &mut o, i as i32, j as i32);
                let px0 = i * aw;
                let p = j * cols + i;
                let col = pal.get(o.c.min(pal.len().saturating_sub(1))).copied().unwrap_or(pal[0]);
                let (glyph, tile) = if o.t {
                    let g = if o.g >= 0 {
                        o.g as usize
                    } else {
                        let hij = hash(i as i32, j as i32);
                        if hash(i as i32, j as i32 + phase31) > 0.88 {
                            let pick = (hash(i as i32 + phase, j as i32) * 8.0).floor() as usize;
                            TG[pick.min(7)]
                        } else if hij > 0.45 {
                            2
                        } else {
                            1
                        }
                    };
                    (g, true)
                } else {
                    let v = o.v.clamp(0.0, 1.0) * 1.0;
                    let g = if v < 0.06 {
                        0
                    } else if o.g >= 0 {
                        if v > 0.12 { o.g as usize } else { 0 }
                    } else {
                        (1.0 + (v * 11.0).floor()).min(11.0) as usize
                    };
                    (g, false)
                };
                if glyph == 0 || glyph >= 24 {
                    continue;
                }
                let moff = glyph * mask.w * mask.h;
                if tile {
                    let shade = (p as u32).wrapping_mul(2654435761) % 3 == 0;
                    let ta = if shade { 0.78 } else { 0.94 };
                    fill_rect(&mut frame, w, h, px0 + gap, py0 + gap, aw - gap, ah - gap, col, ta);
                    if ink_a > 0.0 {
                        draw_mask(&mut frame, w, h, px0, py0, aw, ah, &mask.data[moff..moff + aw * ah], ink, ink_a);
                    }
                } else {
                    let v = o.v.clamp(0.0, 1.0);
                    let b = if v > 0.7 {
                        3
                    } else if v > 0.45 {
                        2
                    } else if v > 0.25 {
                        1
                    } else {
                        0
                    };
                    draw_mask(&mut frame, w, h, px0, py0, aw, ah, &mask.data[moff..moff + aw * ah], col, ALPHA[b]);
                }
            }
        }
        let old = self.pixels.replace(w as u32, h as u32, frame);
        self.frame = old;
    }
}

#[allow(clippy::too_many_arguments)]
fn fill_rect(frame: &mut [u8], w: usize, h: usize, x0: usize, y0: usize, rw: usize, rh: usize, rgb: [u8; 3], a: f32) {
    if rw == 0 || rh == 0 {
        return;
    }
    let x1 = (x0 + rw).min(w);
    let y1 = (y0 + rh).min(h);
    for y in y0..y1 {
        for x in x0..x1 {
            put_rgb(frame, (y * w + x) * 4, rgb, a);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_mask(
    frame: &mut [u8],
    w: usize,
    h: usize,
    x0: usize,
    y0: usize,
    mw: usize,
    mh: usize,
    mask: &[u8],
    rgb: [u8; 3],
    a: f32,
) {
    if a <= 0.0 || x0 >= w || y0 >= h {
        return;
    }
    let rows = mh.min(h - y0);
    let cols = mw.min(w - x0);
    for y in 0..rows {
        let mrow = y * mw;
        let frow = (y0 + y) * w;
        for x in 0..cols {
            if mask[mrow + x] != 0 {
                put_rgb(frame, (frow + x0 + x) * 4, rgb, a);
            }
        }
    }
}


