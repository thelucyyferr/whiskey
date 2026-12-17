//! How the performance panels look, from the settings menu (live) or the
//! start (`LARP_PANEL_*`, set by `larp run` from the menu's file): the corner
//! the small and medium panels sit in, how dark the shade behind the panels
//! is, and which of their parts show.

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

/// A part of the panels that can be hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The frame time and the 1 % low after the rate (small).
    SmallDetail = 0,
}

/// Each part's start variable and key in the menu's file.
pub const PARTS: [(Part, &str); 1] = [(Part::SmallDetail, "panel_small_detail")];

const UNREAD: u32 = u32::MAX;
/// The hidden parts, a bit each ([`UNREAD`] until the start was read).
static HIDDEN: AtomicU32 = AtomicU32::new(UNREAD);
/// The corner: bit 0 the right side, bit 1 the bottom (`u8::MAX` unread).
static CORNER: AtomicU8 = AtomicU8::new(u8::MAX);
/// The shade's strength in percent (`u8::MAX` unread).
static OPACITY: AtomicU8 = AtomicU8::new(u8::MAX);
/// The background's colour, an index into [`COLOURS`] (`u8::MAX` unread).
static COLOUR: AtomicU8 = AtomicU8::new(u8::MAX);

/// A Whiskey HUD color theme: 4-corner background gradient (TL, TR, BL, BR),
/// primary & highlight accents, and hairline border tint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelTheme {
    pub key: &'static str,
    pub corners: [[f32; 3]; 4],
    pub accent: [u8; 3],
    pub accent2: [u8; 3],
    pub border: [u8; 3],
}

/// All 11 built-in Whiskey Panel Themes, matching `Settings -> Graphics -> Panel Theme`.
/// Index 0 (`whiskey`) is the default warm obsidian-amber theme matching Whiskey Launcher.
pub const THEMES: [PanelTheme; 11] = [
    PanelTheme {
        key: "whiskey",
        corners: [[24.0, 20.0, 16.0], [46.0, 34.0, 22.0], [14.0, 12.0, 10.0], [24.0, 19.0, 14.0]],
        accent: [217, 138, 54],
        accent2: [240, 178, 94],
        border: [255, 224, 185],
    },
    PanelTheme {
        key: "black",
        corners: [[10.0, 10.0, 12.0], [26.0, 26.0, 31.0], [6.0, 6.0, 8.0], [14.0, 14.0, 17.0]],
        accent: [217, 138, 54],
        accent2: [243, 179, 92],
        border: [255, 240, 220],
    },
    PanelTheme {
        key: "brown",
        corners: [[52.0, 33.0, 19.0], [88.0, 57.0, 34.0], [38.0, 23.0, 13.0], [58.0, 37.0, 21.0]],
        accent: [229, 163, 77],
        accent2: [247, 201, 126],
        border: [255, 220, 175],
    },
    PanelTheme {
        key: "graphite",
        corners: [[34.0, 36.0, 40.0], [56.0, 59.0, 66.0], [24.0, 26.0, 29.0], [38.0, 40.0, 45.0]],
        accent: [226, 155, 71],
        accent2: [244, 190, 114],
        border: [225, 232, 242],
    },
    PanelTheme {
        key: "midnight",
        corners: [[12.0, 15.0, 32.0], [28.0, 35.0, 68.0], [8.0, 10.0, 22.0], [16.0, 20.0, 42.0]],
        accent: [96, 165, 250],
        accent2: [147, 197, 253],
        border: [195, 218, 255],
    },
    PanelTheme {
        key: "navy",
        corners: [[14.0, 24.0, 54.0], [30.0, 50.0, 98.0], [10.0, 18.0, 40.0], [18.0, 30.0, 66.0]],
        accent: [56, 189, 248],
        accent2: [125, 211, 252],
        border: [185, 225, 255],
    },
    PanelTheme {
        key: "petrol",
        corners: [[10.0, 44.0, 52.0], [20.0, 76.0, 86.0], [7.0, 32.0, 38.0], [12.0, 50.0, 58.0]],
        accent: [45, 212, 191],
        accent2: [94, 234, 212],
        border: [185, 248, 240],
    },
    PanelTheme {
        key: "forest",
        corners: [[15.0, 44.0, 26.0], [30.0, 76.0, 44.0], [10.0, 32.0, 18.0], [18.0, 50.0, 30.0]],
        accent: [74, 222, 128],
        accent2: [134, 239, 172],
        border: [190, 245, 210],
    },
    PanelTheme {
        key: "wine",
        corners: [[64.0, 14.0, 28.0], [104.0, 28.0, 48.0], [46.0, 10.0, 20.0], [72.0, 18.0, 32.0]],
        accent: [251, 113, 133],
        accent2: [253, 164, 175],
        border: [255, 205, 215],
    },
    PanelTheme {
        key: "plum",
        corners: [[68.0, 34.0, 78.0], [112.0, 58.0, 112.0], [48.0, 24.0, 62.0], [68.0, 30.0, 78.0]],
        accent: [232, 121, 249],
        accent2: [240, 171, 252],
        border: [248, 210, 255],
    },
    PanelTheme {
        key: "violet",
        corners: [[44.0, 24.0, 84.0], [76.0, 44.0, 128.0], [32.0, 16.0, 62.0], [50.0, 26.0, 90.0]],
        accent: [167, 139, 250],
        accent2: [196, 181, 253],
        border: [224, 212, 255],
    },
];

/// The background's colours by their keys in the menu's file, whiskey first (the default); each at
/// its corners (top left, top right, bottom left, bottom right): a little lighter at the top right.
pub const COLOURS: [(&str, [[f32; 3]; 4]); 11] = [
    ("whiskey", THEMES[0].corners),
    ("black", THEMES[1].corners),
    ("brown", THEMES[2].corners),
    ("graphite", THEMES[3].corners),
    ("midnight", THEMES[4].corners),
    ("navy", THEMES[5].corners),
    ("petrol", THEMES[6].corners),
    ("forest", THEMES[7].corners),
    ("wine", THEMES[8].corners),
    ("plum", THEMES[9].corners),
    ("violet", THEMES[10].corners),
];

/// Active Whiskey panel theme (gradient + accents + border tint).
pub fn theme() -> &'static PanelTheme {
    let mut i = COLOUR.load(Ordering::Relaxed);
    if i == u8::MAX {
        let wanted = var("panel_color").unwrap_or_default();
        i = THEMES
            .iter()
            .position(|t| t.key.eq_ignore_ascii_case(wanted.trim()))
            .unwrap_or(0) as u8;
        COLOUR.store(i, Ordering::Relaxed);
    }
    &THEMES[usize::from(i).min(THEMES.len() - 1)]
}

/// The background's colour at its corners.
pub fn background() -> [[f32; 3]; 4] {
    theme().corners
}


fn var(key: &str) -> Option<String> {
    std::env::var(format!("LARP_{}", key.to_ascii_uppercase())).ok().filter(|v| !v.trim().is_empty())
}

fn corner_of(value: &str) -> u8 {
    match value.trim() {
        "top-right" | "right" => 1,
        "bottom-left" => 2,
        "bottom-right" => 3,
        _ => 0,
    }
}

fn opacity_of(value: &str) -> u8 {
    value.trim().parse::<u32>().map_or(75, |p| p.min(100) as u8)
}

fn off(value: &str) -> bool {
    matches!(value.trim(), "0" | "off" | "false")
}

fn hidden() -> u32 {
    let h = HIDDEN.load(Ordering::Acquire);
    if h != UNREAD {
        return h;
    }
    let read = PARTS.iter().fold(0, |acc, (part, key)| match var(key) {
        Some(v) if off(&v) => acc | 1 << *part as u32,
        _ => acc,
    });
    let _ = HIDDEN.compare_exchange(UNREAD, read, Ordering::AcqRel, Ordering::Acquire);
    HIDDEN.load(Ordering::Acquire)
}

/// Whether `part` shows.
pub fn shows(part: Part) -> bool {
    hidden() & 1 << part as u32 == 0
}

/// The corner: whether it is on the right, and whether at the bottom.
pub fn sides() -> (bool, bool) {
    let mut c = CORNER.load(Ordering::Relaxed);
    if c == u8::MAX {
        c = corner_of(&var("panel_corner").unwrap_or_default());
        CORNER.store(c, Ordering::Relaxed);
    }
    (c & 1 != 0, c & 2 != 0)
}

/// The shade's strength behind the panels, 0 to 1.
pub fn opacity() -> f32 {
    let mut p = OPACITY.load(Ordering::Relaxed);
    if p == u8::MAX {
        p = var("panel_opacity").map_or(75, |v| opacity_of(&v));
        OPACITY.store(p, Ordering::Relaxed);
    }
    f32::from(p) / 100.0
}

/// The panels' size and their letters' size, in percent (`u8::MAX` unread).
static SCALE: AtomicU8 = AtomicU8::new(u8::MAX);

fn percent(at: &AtomicU8, key: &str) -> f32 {
    let mut p = at.load(Ordering::Relaxed);
    if p == u8::MAX {
        p = var(key).and_then(|v| v.trim().parse::<u32>().ok()).map_or(100, |v| v.clamp(50, 200) as u8);
        at.store(p, Ordering::Relaxed);
    }
    f32::from(p) / 100.0
}

/// How much larger (or smaller) the panels are drawn than their own size.
pub fn scale() -> f32 {
    percent(&SCALE, "panel_scale")
}

/// Sets an option of the panels by its key in the menu's file, at once.
/// False if the key is not one of theirs.
pub fn set(key: &str, value: &str) -> bool {
    match key {
        "panel_corner" => CORNER.store(corner_of(value), Ordering::Relaxed),
        "panel_opacity" => OPACITY.store(opacity_of(value), Ordering::Relaxed),
        "panel_scale" => SCALE.store(value.trim().parse::<u32>().map_or(100, |v| v.clamp(50, 200)) as u8, Ordering::Relaxed),
        "panel_color" => COLOUR.store(
            THEMES
                .iter()
                .position(|t| t.key.eq_ignore_ascii_case(value.trim()))
                .unwrap_or(0) as u8,
            Ordering::Relaxed,
        ),
        _ => {
            let Some(&(part, _)) = PARTS.iter().find(|(_, k)| *k == key) else { return false };
            let bit = 1 << part as u32;
            let now = hidden();
            let _ = HIDDEN.compare_exchange(now, if off(value) { now | bit } else { now & !bit }, Ordering::AcqRel, Ordering::Acquire);
        }
    }
    true
}

/// Where a box `(w, h)` goes in an output `(width, height)`: in the corner,
/// `margin` from its edges (at the edge where it does not fit).
pub(crate) fn place((w, h): (u32, u32), (width, height): (u32, u32), margin: u32) -> (u32, u32) {
    let (right, bottom) = sides();
    let (room_x, room_y) = (width.saturating_sub(w), height.saturating_sub(h));
    let x = if right { room_x.saturating_sub(margin) } else { margin.min(room_x) };
    let y = if bottom { room_y.saturating_sub(margin) } else { margin.min(room_y) };
    (x, y)
}
