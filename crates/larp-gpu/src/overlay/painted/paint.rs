// Ported from the author's own panels for VIctory and Darner (their `hud.rs`): the palette.
//! What a painted panel is drawn from: the figures of the moment ([`Snapshot`]) and the palette.

/// The figures a painted panel is drawn from, taken every half second.
#[derive(Clone)]
pub(super) struct Snapshot {
    /// The title's frame rate, its frame time and the 1 % low's rate.
    pub(super) fps: f64,
    pub(super) frame_ms: f64,
    pub(super) low1_fps: f64,
    /// Frame generation: frames shown for each of the title's (0: off), and whether it is AMD's.
    pub(super) generation: (u32, bool),
    /// The frames a second the screen shows (generated ones included).
    pub(super) screen_fps: f64,
    /// Whether any frame counts yet (until then the figures show "--").
    pub(super) counted: bool,
    /// Configured FG multiplier from LARP_FRAME_GENERATION (so FG stays visible even in menus/loading).
    pub(super) fg_configured: u32,
    /// Render and output dimensions for the "Render WxH > WxH" row.
    pub(super) render_size: (u32, u32),
    pub(super) output_size: (u32, u32),
    pub(super) height: u32,
}

// Whiskey Signature Palette (sRGB 0..255): warm ivory, taupe label, Whiskey amber-orange, bright gold FG.
pub(super) const O_WHITE: [u8; 3] = [252, 248, 242];
pub(super) const O_LABEL: [u8; 3] = [176, 162, 148];
pub(super) const O_CYAN: [u8; 3] = [252, 206, 98];
pub(super) const O_AMBER: [u8; 3] = [232, 132, 42];
