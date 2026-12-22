//! The card's memory as one budget for the whole layer: what the system
//! allows, what the layer aims to stay under, and what each pool may be
//! asked to give up for it.
//!
//! The system accounts a budget of the card's own memory to the process and
//! does not refuse what goes past it: it moves the excess to the PC's
//! memory, the card then reads it from there, and frames take seconds until
//! the device is removed (two release runs on a card with a budget of
//! 7.1 GB, as a Series S: 11.8 and 13.6 GB in use at the removal). Nothing
//! of the title's sizes itself by the host's card (its budgets are constants
//! by console), so the bound is the layer's to keep. `crate::hostmem` is
//! the account of what each pool holds; this module is what is done with it.
//!
//! **The figures.** The system's budget and use ([`figures`]) are asked once
//! a frame and held: every reader in a frame goes by the same figures, and
//! a copy made on a title thread costs no call into the system. The launch
//! may name a lower budget (`larp run --card-budget`, [`ask`]): for a
//! card other programs share, and for a run on a large card that is to
//! behave as a small one.
//!
//! **The target** is the budget less a margin ([`Figures::target`]): the
//! system's budget moves by hundreds of MB while a title runs, and what no
//! pool names (the runtime's and the driver's own) grows with it. The layer
//! aims to keep the use at or under the target.
//!
//! **The classes.** A pool is of one class ([`Class`]), which says what is
//! done with it when the use nears the target, in this order:
//! - a cache is dropped (the kept mip textures, `crate::mips` `Store::trim`;
//!   free space of the layer's heaps);
//! - what can be placed in the PC's memory instead is placed there
//!   ([`may_place`], asked when a copy is made);
//! - the title's own demand is left to the title, which bounds it by its
//!   stream budget: that budget stepped down while the world ran had the
//!   title retry refused loads tens of thousands of times a frame and shed
//!   slowly, so nothing here moves it; the player can ask for coarser
//!   streamed textures (the texture detail, [`ask_texture_drop`]), and the
//!   streaming pressure ([`Pressure`]) thins far textures first while the
//!   pool refuses or the card is past its target, which the title then
//!   streams by its own level choice;
//! - the rest is required and is never refused.
//!
//! What was given up is counted in every build and said with the account's
//! line ([`line`]).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use crate::hostmem::Pool;

/// What may be done with a pool's memory when the use nears the target
/// (module comment), in the order it is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Class {
    /// Held to save work, made again from what the title or the layer still
    /// has: dropped first.
    Cache = 0,
    /// On the card for speed, with a variant in the PC's memory.
    Placeable,
    /// What the title streams, bounded by its own stream budget.
    TitleDemand,
    /// What the title's frame cannot do without.
    Required,
}

/// Every class, in [`Class`]'s order, with its name in the line.
pub(crate) const CLASSES: [(Class, &str); 4] = [
    (Class::Cache, "cache"),
    (Class::Placeable, "placeable"),
    (Class::TitleDemand, "the title's streaming"),
    (Class::Required, "required"),
];

/// The class of `pool`'s memory on the card. The streamed textures are two
/// classes in one pool: the kept ones are a cache, counted apart by the
/// caller (`crate::mips::kept_bytes`).
pub(crate) fn class(pool: Pool) -> Class {
    match pool {
        Pool::Streamed | Pool::Geometry => Class::TitleDemand,
        Pool::Copies | Pool::Bind => Class::Placeable,
        Pool::Textures
        | Pool::FedHeap
        | Pool::RayTracing
        | Pool::FrameGen
        | Pool::Sharpen
        | Pool::Upload
        | Pool::ReadBack
        | Pool::Diagnostics
        | Pool::AliasPool => Class::Required,
    }
}

/// The budget the launch asked for, in bytes; 0: the system's.
static ASKED: AtomicU64 = AtomicU64::new(0);

/// The launch names a budget of the card's memory (`larp run
/// --card-budget`), in bytes: it takes the place of the system's where it
/// is lower. Call before the title runs.
pub fn ask(budget: Option<u64>) {
    ASKED.store(budget.unwrap_or(0), Relaxed);
    if let Some(b) = budget {
        tracing::info!("card memory: budget {} MB (--card-budget); the lower of it and the system's holds", b >> 20);
    }
}

/// The card's memory as the layer goes by it, in bytes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Figures {
    /// The budget: the system's, or the launch's where that is lower.
    pub(crate) budget: u64,
    /// The system's own budget.
    pub(crate) system: u64,
    /// The card's own memory in use, by the system's count.
    pub(crate) used: u64,
}

impl Figures {
    /// What the layer aims to stay under: the budget less a thirty-second
    /// of it, at least [`MARGIN_LEAST`] (upstream PR #5690). When
    /// `LARP_STREAMLINE_VRAM_GUARD=1` is enabled on a `< 7 GiB` card, reserves
    /// [`MARGIN_FG_6GB`] (384 MiB) when any Frame Generation backend (Native
    /// NGX, Streamline, FSR) is active — or [`MARGIN_STREAMLINE_6GB`] (256 MiB)
    /// without FG — so hidden FG buffers never push local VRAM over the WDDM
    /// Shared-RAM cliff.
    pub(crate) fn target(&self) -> u64 {
        let margin = guard_margin(self.budget, streamline_vram_guard(), fg_active());
        self.budget.saturating_sub(margin)
    }

    /// The free space the streamed textures' heaps are held at while the
    /// use is near the target (`crate::mips` `Store::trim`): what the
    /// textures of the next frames take with no heap made. A sixteenth of
    /// the budget, between [`RESERVE_LEAST`] and [`RESERVE_MOST`].
    pub(crate) fn reserve(&self) -> u64 {
        (self.budget / 16).clamp(RESERVE_LEAST, RESERVE_MOST)
    }

    /// Free-space cushion demanded in `mips::Store::trim` before evicting kept
    /// mips. Any extra WDDM guard cushion already deducted from `target()`
    /// beyond `MARGIN_LEAST` is credited against `reserve()` so `< 7 GiB` GPUs
    /// with `LARP_STREAMLINE_VRAM_GUARD=1` do not double-subtract 384 + 322 MiB
    /// and wipe `kept_mb` permanently to 0 MB.
    pub(crate) fn mip_trim_reserve(&self) -> u64 {
        let target = self.target();
        let guard_extra = self.budget.saturating_sub(target).saturating_sub(MARGIN_LEAST);
        self.reserve().saturating_sub(guard_extra)
    }

    /// True when the card's reported local VRAM usage exceeds its budget.
    pub(crate) fn over_budget(&self) -> bool {
        self.budget != 0 && self.used > self.budget
    }
}

/// The least margin between the budget and the target (upstream PR #5690:
/// 160 MiB / budget/32 raises a 6 GB card's target from 4,830 to 4,991 MB
/// while staying 161 MB safely below the 5,152 MB WDDM cliff).
const MARGIN_LEAST: u64 = 160 << 20;
/// Extra WDDM cliff cushion (256 MiB) on `< 7 GiB` cards with guard enabled.
const MARGIN_STREAMLINE_6GB: u64 = 256 << 20;
/// Extra WDDM cliff cushion (384 MiB) for Native NGX / Streamline / FSR Frame
/// Generation on `< 7 GiB` cards (`5152 - 384 = 4768 MB` target) so WDDM does
/// not evict local VRAM into Shared RAM during FG spikes.
const MARGIN_FG_6GB: u64 = 384 << 20;
const STREAMLINE_GUARD_UNDER: u64 = 7 << 30;

fn guard_margin(budget: u64, guard_on: bool, fg_on: bool) -> u64 {
    if guard_on && budget < STREAMLINE_GUARD_UNDER {
        let floor = if fg_on { MARGIN_FG_6GB } else { MARGIN_STREAMLINE_6GB };
        (budget / 32).max(floor)
    } else {
        (budget / 32).max(MARGIN_LEAST)
    }
}

pub(crate) fn streamline_vram_guard() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_STREAMLINE_VRAM_GUARD")
            .ok()
            .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true" | "yes"));
        if on {
            tracing::info!("card memory: 6 GB WDDM VRAM anti-spill guard enabled (LARP_STREAMLINE_VRAM_GUARD=1)");
        }
        on
    })
}
/// The bounds of [`Figures::reserve`].
const RESERVE_LEAST: u64 = 256 << 20;
const RESERVE_MOST: u64 = 1 << 30;

/// How long figures are held when no frame begins (a load).
const HELD: Duration = Duration::from_millis(50);

/// The last look at the system: the frame and the time of it, what it
/// gave, and the bytes of the streamed textures' heaps then.
struct Look {
    frame: u64,
    at: Option<Instant>,
    figures: Option<Figures>,
    heaps: u64,
}

static LOOK: Mutex<Look> = Mutex::new(Look { frame: 0, at: None, figures: None, heaps: 0 });

/// The figures of this frame and the streamed textures' heaps' bytes at the
/// look that gave them; the system is asked at the first call of a frame
/// (and after [`HELD`] where none begins). `None`: the system reports none,
/// or no host is made yet (the frame line's telemetry asks too, and must
/// not make one).
fn look() -> (Option<Figures>, u64) {
    // Before the look is kept: a later caller with a host gets its own.
    let Some(host) = crate::host::host_if_initialized() else {
        return (None, 0);
    };
    let frame = crate::frame::current();
    let mut l = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if l.at.is_some_and(|at| l.frame == frame && at.elapsed() < HELD) {
        return (l.figures, l.heaps);
    }
    let asked = ASKED.load(Relaxed);
    l.figures = host.video_memory().map(|[system, used, ..]| Figures {
        budget: if asked == 0 { system } else { system.min(asked) },
        system,
        used,
    });
    l.heaps = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps);
    PLACED_SINCE.store(0, Relaxed);
    (l.frame, l.at) = (frame, Some(Instant::now()));
    add(LOOKS, 1);
    if l.figures.is_some_and(|f| f.used > f.target()) {
        add(LOOKS_OVER, 1);
    }
    (l.figures, l.heaps)
}

/// The card's memory as the layer goes by it this frame; `None`: the
/// system reports no figures.
pub(crate) fn figures() -> Option<Figures> {
    look().0
}

/// Queries fresh local VRAM figures directly from DXGI (bypassing the per-frame
/// cache) for one-shot large allocation budget checks (e.g. neural rendering).
pub(crate) fn fresh_figures() -> Option<Figures> {
    let host = crate::host::host_if_initialized()?;
    let asked = ASKED.load(Relaxed);
    host.video_memory().map(|[system, used, ..]| Figures {
        budget: if asked == 0 { system } else { system.min(asked) },
        system,
        used,
    })
}

/// The texture detail the player asked for (`larp_game` `settings.rs`
/// `Target::TextureDetail`): how many levels below the title's choice every
/// streamed texture is asked for, 0 to 2. The title's own band choice is
/// replaced whole by one that takes this many bands off its answer
/// (`apps/larp` `hooks.rs` `stream_band`); the title then drops the
/// levels through its own jobs and sets its own views. Textures loaded
/// whole with their resource have no bands and keep every level.
static TEXTURE_DROP: AtomicU64 = AtomicU64::new(0);

/// Whether the title's band choice is the layer's (`stream_band` placed).
static TEXTURE_DROP_PLACED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The player's texture detail: `levels` below the title's choice.
pub fn ask_texture_drop(levels: u32) {
    let levels = levels.min(MOST_TEXTURE_DROP);
    if TEXTURE_DROP.swap(u64::from(levels), Relaxed) != u64::from(levels) {
        tracing::info!("card memory: streamed textures {levels} levels below the title's choice");
    }
}

/// The most levels [`ask_texture_drop`] takes: the bands are four, and the
/// coarsest stays.
const MOST_TEXTURE_DROP: u32 = 2;

/// The levels below the title's choice; read at every band the title
/// chooses.
pub fn texture_drop() -> u32 {
    TEXTURE_DROP.load(Relaxed) as u32
}

/// The levels below the title's choice for a texture the title put in
/// `band` (0 the coarsest, 3 the finest and nearest): the player's texture
/// detail, or the streaming pressure's where that asks for more
/// ([`Pressure`]). Called at every band the title chooses; the pressure is
/// stepped by the frame ([`pressure_tick`]), not here: the title chooses
/// bands only when it looks at a texture again, which may be seldom.
/// True when a `< 7 GiB` card with `LARP_STREAMLINE_VRAM_GUARD=1` has exceeded
/// its raw WDDM budget (`used > budget`); stays set with hysteresis until
/// `used <= target`, allowing Level 3 to thin mid-distance Band 2 (`[2, 2, 2, 0]`)
/// while leaving nearest Band 3 untouched.
static CARD_OVER_BUDGET_GUARD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// True when a `< 7 GiB` card with `LARP_STREAMLINE_VRAM_GUARD=1` is severely
/// spilling past WDDM budget (especially during close-up cutscene prestream
/// bursts where almost all assets sit in near Band 3). Drops Band 3 by 1 mip
/// *relative* to the user's `texture_drop()` (`0 -> 1`, `1 -> 2`) until VRAM
/// recovers back `<= budget - 192 MiB`, stopping WDDM PCIe paging collapses and
/// ping-pong oscillations without touching GPUs `>= 8 GiB` or normal gameplay.
static CARD_CRITICAL_OVER_GUARD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const CRITICAL_OVER_MARGIN: u64 = 128 << 20;
const CRITICAL_OVER_CUTSCENE_MARGIN: u64 = 64 << 20;
const CRITICAL_OVER_RECOVER_MARGIN: u64 = 192 << 20;

#[inline]
fn critical_over_triggered(proactive: bool, cutscene: bool, used: u64, budget: u64) -> bool {
    if !proactive {
        return false;
    }
    let margin = if cutscene { CRITICAL_OVER_CUTSCENE_MARGIN } else { CRITICAL_OVER_MARGIN };
    used > budget.saturating_add(margin)
}

#[inline]
fn critical_over_recovered(proactive: bool, used: u64, budget: u64) -> bool {
    !proactive || used <= budget.saturating_sub(CRITICAL_OVER_RECOVER_MARGIN)
}

#[cfg(test)]
#[test]
fn critical_over_guard_triggers_earlier_in_cutscenes_and_stays_off_for_large_cards() {
    let budget = 5152 << 20;
    assert!(!critical_over_triggered(false, true, 6000 << 20, budget));
    assert!(!critical_over_triggered(true, false, budget + (120 << 20), budget));
    assert!(critical_over_triggered(true, false, budget + (129 << 20), budget));
    assert!(!critical_over_triggered(true, true, budget + (60 << 20), budget));
    assert!(critical_over_triggered(true, true, budget + (65 << 20), budget));
    // Recovery requires settling <= budget - 192 MiB to prevent ping-pong.
    assert!(!critical_over_recovered(true, budget, budget));
    assert!(!critical_over_recovered(true, budget - (128 << 20), budget));
    assert!(critical_over_recovered(true, budget - (192 << 20), budget));
    assert!(critical_over_recovered(false, budget + (500 << 20), budget));
}

/// Minimum `Pool::RayTracing` VRAM residency before `world_live` releases
/// pre-primed L3 thinning (startup menu/BVH scratch allocates `< 1 MiB` before
/// the 3D world spawns, which would otherwise decay pre-primed L3 to L0).
const WORLD_LIVE_RT_MIN: u64 = 32 << 20;
/// Fallback streamed-pool threshold when RT is disabled: sits above the
/// ~2.0 GiB loading-screen pre-stream so pre-primed L3 never drops early on
/// the loading screen, while still releasing once a full 3D scene is resident.
const WORLD_LIVE_FALLBACK_POOL: u64 = 3200 << 20;

#[inline]
fn world_live_from(rt_bytes: u64, pool_bytes: u64) -> bool {
    rt_bytes >= WORLD_LIVE_RT_MIN || pool_bytes >= WORLD_LIVE_FALLBACK_POOL
}

#[cfg(test)]
#[test]
fn world_live_holds_preprime_across_loading_screen_pool_growth() {
    assert!(!world_live_from(0, 2052 << 20));
    assert!(!world_live_from(16 << 20, 2052 << 20));
    assert!(world_live_from(WORLD_LIVE_RT_MIN, 512 << 20));
    assert!(world_live_from(0, WORLD_LIVE_FALLBACK_POOL));
}

#[inline]
fn band_drop_for(user_drop: u32, level: u32, band: u32, guard_mid_tight: bool, guard_near_relief: bool) -> u32 {
    let drop = adaptive_drop_with_guard(level, band, guard_mid_tight);
    let base = user_drop.max(drop);
    if guard_near_relief && level >= 3 && band == 3 {
        base.max(user_drop.saturating_add(1)).min(MOST_TEXTURE_DROP)
    } else {
        base
    }
}

pub fn band_drop(band: u32) -> u32 {
    BAND_CALLS.fetch_add(1, Relaxed);
    let level = PRESSURE_LEVEL.load(Relaxed) as u32;
    let guard_mid_tight = CARD_OVER_BUDGET_GUARD.load(Relaxed);
    let guard_near_relief = CARD_CRITICAL_OVER_GUARD.load(Relaxed);
    band_drop_for(texture_drop(), level, band, guard_mid_tight, guard_near_relief)
}

/// Bands chosen since the start, for the pressure's periodic line.
static BAND_CALLS: AtomicU64 = AtomicU64::new(0);

/// The levels the streaming pressure `level` takes off a texture in `band`:
/// the farthest bands first, the nearest last, so what is in front of the
/// camera keeps its detail longest (band 3 stays mip-0 through level 3, and
/// even emergency level 4 drops at most 1 level on band 3).
///
/// | level | bands 0-1 (far) | band 2 | band 3 (near) |
/// |-------|-----------------|--------|---------------|
/// | 0     | 0               | 0      | 0             |
/// | 1     | 1               | 0      | 0             |
/// | 2     | 1               | 1      | 0             |
/// | 3     | 2               | 1 (2*) | 0             |
/// | 4     | 2               | 2      | 1             |
///
/// `*` On `< 7 GiB` cards with `LARP_STREAMLINE_VRAM_GUARD=1` that have crossed
/// their raw WDDM budget (`guard_mid_tight == true`), level 3 steps mid-distance
/// band 2 to 2 levels down so `Streamed` cannot explode past the WDDM cliff
/// while nearest band 3 remains at 0.
#[cfg(test)]
pub(crate) fn adaptive_drop(level: u32, band: u32) -> u32 {
    adaptive_drop_with_guard(level, band, false)
}

pub(crate) fn adaptive_drop_with_guard(level: u32, band: u32, guard_mid_tight: bool) -> u32 {
    let far = band <= 1;
    match level {
        0 => 0,
        1 => u32::from(far),
        2 => u32::from(band <= 2),
        3 => {
            if far || (guard_mid_tight && band == 2) {
                2
            } else {
                u32::from(band == 2)
            }
        }
        _ => if band <= 2 { MOST_TEXTURE_DROP } else { 1 },
    }
}

/// The streaming pressure: how far the streamed textures are thinned below
/// the title's choice, by distance ([`adaptive_drop`]), so the title's
/// streamed pool and the card hold what is near and needed now.
///
/// The title's streaming is sized for a console's memory. On a small card
/// its pool fills, and the title then retries the loads refused at the
/// pool's budget without end: tens of millions of refusals a minute, each
/// under its pager's lock, the CPU spent on them and the refused models
/// (roads, faces) and their lighting left out (#3080). Thinning far textures
/// gives that room back to what is near, which the title then streams by its
/// own jobs; its own priorities and prefetch by motion stay its own.
///
/// Stepped once a frame: up one level after [`RAISE_FRAMES`] frames in a row
/// with refusals at the pool's budget or the card's use past its target;
/// down one after a calm of [`LOWER_FRAMES`] frames (no refusals, the pool
/// under nine tenths of its budget, the card under its target), the calm
/// asked for doubling each time a lowering is undone soon after
/// ([`BOUNCE_FRAMES`]), up to [`MOST_BOUNCES`] doublings. A card with room
/// stays at level 0: nothing changes there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pressure {
    pub(crate) level: u32,
    /// Frames in a row under pressure, and calm.
    hot: u32,
    calm: u32,
    /// Frames in a row at `CARD_OVER_MOST` while raw VRAM exceeds `budget + HARD_GUARD`.
    hard_over: u32,
    /// Whether level 3 was entered via sustained hard VRAM overflow (holds until under target).
    card_escalated: bool,
    /// Lowerings undone soon after, which lengthen the calm asked for.
    bounces: u32,
    /// Frames since the last lowering (saturating).
    since_lower: u32,
}

/// One frame's figures for [`Pressure::step`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sample {
    /// Hand-outs refused at the pool's budget or for room since the last step.
    pub(crate) refused: u64,
    /// The pool's use in thousandths of its budget.
    pub(crate) pool_milli: u64,
    /// The card's use is past the layer's target.
    pub(crate) card_over: bool,
    /// Raw VRAM exceeds `budget + HARD_GUARD` on a `< 10 GiB` card with FG active.
    pub(crate) card_hard_over: bool,
}

pub(crate) const MOST_PRESSURE: u32 = 4;
/// The most the card past its target raises the pressure to (far and middle
/// bands thinned, the nearest whole).
const CARD_OVER_MOST: u32 = 2;
/// Sustained hard over-budget escalation cap: `[2, 2, 1, 0]` (nearest band stays full;
/// level 4 stays strictly refusal-only).
const CARD_HARD_OVER_MOST: u32 = 3;
const HARD_OVER_ESCALATE_FRAMES: u32 = 300;
/// Faster proactive Level 3 escalation (~3-4 s) on `< 7 GiB` cards when
/// `LARP_STREAMLINE_VRAM_GUARD=1` is active so VRAM brakes before WDDM paging.
const HARD_OVER_ESCALATE_FRAMES_GUARD: u32 = 90;
/// Proactive guard trigger headroom below budget (`64 MiB`, i.e. ~`5088 MB` on
/// a `5152 MB` 6 GB card) so Level 3 engages before hitting the WDDM cliff.
const PROACTIVE_GUARD_MARGIN: u64 = 64 << 20;
const RAISE_FRAMES: u32 = 8;
const LOWER_FRAMES: u32 = 450;
/// Fast recovery from emergency levels (`> CARD_OVER_MOST`) once refusals
/// stop, so temporary load-screen refusals never leave near textures down.
const LOWER_EMERGENCY_FRAMES: u32 = 120;
const BOUNCE_FRAMES: u32 = 300;
const MOST_BOUNCES: u32 = 3;

/// Hard headroom below the WDDM budget where [`effective_used`] stops
/// crediting free space in layer heaps and converges smoothly to raw `used`.
const HARD_GUARD: u64 = 96 << 20;

/// Continuous, strictly monotonic effective VRAM usage: credits up to half
/// of free space held inside layer heaps (`free_heaps / 2`), smoothly tapered
/// to `0` as `f.used` approaches `f.budget - HARD_GUARD` (no step cliff).
pub(crate) fn effective_used_with(f: Figures, free_heaps: u64) -> u64 {
    let headroom = f.budget.saturating_sub(HARD_GUARD).saturating_sub(f.used);
    let credit = (free_heaps / 2).min(headroom);
    f.used.saturating_sub(credit)
}

/// [`effective_used_with`] using current layer-heap free space.
pub(crate) fn effective_used(f: Figures) -> u64 {
    let free_heaps = crate::hostmem::now().free[crate::hostmem::Place::Card as usize];
    effective_used_with(f, free_heaps)
}

impl Default for Pressure {
    fn default() -> Self {
        Self::NEW
    }
}

impl Pressure {
    /// At level 0, with no lowering behind it.
    const NEW: Pressure = Pressure {
        level: 0,
        hot: 0,
        calm: 0,
        hard_over: 0,
        card_escalated: false,
        bounces: 0,
        since_lower: u32::MAX,
    };

    /// Steps by one frame's figures; the new level if it changed.
    pub(crate) fn step(&mut self, s: Sample) -> Option<u32> {
        self.step_with(s, HARD_OVER_ESCALATE_FRAMES)
    }

    pub(crate) fn step_with(&mut self, s: Sample, hard_over_frames: u32) -> Option<u32> {
        self.since_lower = self.since_lower.saturating_add(1);
        // The card past its target raises only to CARD_OVER_MOST and holds
        // there: much of its use is no streamed texture's (the runtime's,
        // the title's targets and geometry), and thinning the near ones for
        // it would leave them blurred for good. Refusals raise to the top.
        let card_pressed = s.card_over && self.level < CARD_OVER_MOST;
        let pressed = s.refused > 0 || card_pressed;
        if pressed {
            self.calm = 0;
            self.hard_over = 0;
            self.hot += 1;
            if self.hot >= RAISE_FRAMES && self.level < MOST_PRESSURE {
                self.hot = 0;
                if self.since_lower <= BOUNCE_FRAMES {
                    self.bounces = (self.bounces + 1).min(MOST_BOUNCES);
                }
                self.level += 1;
                return Some(self.level);
            }
            return None;
        }
        self.hot = 0;
        // Sustained hard over-budget (> budget + HARD_GUARD for ~10s) at level 2
        // escalates once to level 3 ([2, 2, 1, 0]: keeps nearest textures full,
        // trims far/mid bands) to pull VRAM back under WDDM paging. Level 4 stays
        // strictly refusal-only.
        if self.level == CARD_OVER_MOST && s.card_hard_over {
            self.calm = 0;
            self.hard_over += 1;
            if self.hard_over >= hard_over_frames {
                self.hard_over = 0;
                self.level = CARD_HARD_OVER_MOST;
                self.card_escalated = true;
                return Some(self.level);
            }
            return None;
        }
        self.hard_over = 0;
        // Above CARD_OVER_MOST (3-4): hold level 3 while VRAM is still over
        // target after a hard-over escalation (prevents 2<->3 oscillation),
        // otherwise recover quickly back toward CARD_OVER_MOST once refusals cease.
        if self.level > CARD_OVER_MOST {
            if self.level == CARD_HARD_OVER_MOST && (s.card_hard_over || (self.card_escalated && s.card_over)) {
                self.calm = 0;
                return None;
            }
            self.calm += 1;
            if self.calm >= LOWER_EMERGENCY_FRAMES {
                self.calm = 0;
                self.level -= 1;
                self.since_lower = 0;
                if self.level <= CARD_OVER_MOST {
                    self.card_escalated = false;
                }
                return Some(self.level);
            }
            return None;
        }
        if s.pool_milli >= 900 || (s.card_over && self.level <= CARD_OVER_MOST) {
            // Full but taking what it asks: hold.
            self.calm = 0;
            return None;
        }
        self.calm += 1;
        if self.level > 0 && self.calm >= LOWER_FRAMES << self.bounces {
            self.calm = 0;
            self.level -= 1;
            self.since_lower = 0;
            if self.level == 0 {
                self.bounces = self.bounces.saturating_sub(1);
            }
            return Some(self.level);
        }
        None
    }
}

/// [`Pressure::level`], read at every band.
static PRESSURE_LEVEL: AtomicU64 = AtomicU64::new(0);
/// The frame the pressure was last stepped in.
static PRESSURE_FRAME: AtomicU64 = AtomicU64::new(u64::MAX);
/// Active dynamic Auto-LOD cap for `< 7 GiB` cards with `LARP_STREAMLINE_VRAM_GUARD=1`
/// (stored as `f32::to_bits()`; `0` means inactive / normal user choice).
static AUTO_LOD_SCALE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Returns the active dynamic Auto-LOD `object_detail_distance` cap (`Some(0.85)`
/// or `Some(0.75)`) when a `< 7 GiB` card with `LARP_STREAMLINE_VRAM_GUARD=1` is
/// over WDDM VRAM headroom, or `None` when VRAM is healthy / on `>= 8 GB` cards.
pub fn auto_lod_scale() -> Option<f32> {
    let bits = AUTO_LOD_SCALE.load(Relaxed);
    (bits != 0).then(|| f32::from_bits(bits))
}

/// Hysteresis state machine for the `< 7 GiB` dynamic Auto-LOD governor.
/// Steps down `1.0 -> 0.85` above `budget - 100 MiB`, `0.85 -> 0.75` above
/// `budget + 96 MiB`, and emergency Tier 3 `0.75 -> 0.65` above `budget + 192 MiB`
/// (after 90 frames / ~3 s), then recovers cleanly `0.65 -> 0.75 -> 0.85 -> 1.0`
/// once VRAM settles below `budget`, `budget - 96 MiB`, and `budget - 192 MiB`
/// so scenes never get stuck low-poly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AutoLod {
    /// 0 = normal (None / 1.0), 1 = 0.85, 2 = 0.75, 3 = 0.65.
    tier: u8,
    hot: u32,
    calm: u32,
}

const AUTO_LOD_DOWN_FRAMES: u32 = 150;
const AUTO_LOD_TIER3_DOWN_FRAMES: u32 = 90;
const AUTO_LOD_UP_FRAMES: u32 = 300;
const AUTO_LOD_TIER1_OVER_BUDGET: u64 = 32 << 20;
const AUTO_LOD_TIER2_OVER_BUDGET: u64 = 96 << 20;
const AUTO_LOD_TIER3_OVER_BUDGET: u64 = 192 << 20;
const AUTO_LOD_RECOVER_TIER2_MARGIN: u64 = 96 << 20;
const AUTO_LOD_RECOVER_TIER1_MARGIN: u64 = 96 << 20;

impl AutoLod {
    const NEW: Self = Self { tier: 0, hot: 0, calm: 0 };

    fn scale(tier: u8) -> Option<f32> {
        match tier {
            0 => None,
            1 => Some(0.85),
            2 => Some(0.75),
            _ => Some(0.65),
        }
    }

    fn step(&mut self, active: bool, used: u64, budget: u64, _target: u64) -> Option<Option<f32>> {
        if !active || budget == 0 {
            if self.tier != 0 {
                self.tier = 0;
                self.hot = 0;
                self.calm = 0;
                return Some(None);
            }
            self.hot = 0;
            self.calm = 0;
            return None;
        }
        let press_tier1 = used > budget.saturating_add(AUTO_LOD_TIER1_OVER_BUDGET);
        let press_tier2 = used > budget.saturating_add(AUTO_LOD_TIER2_OVER_BUDGET);
        let press_tier3 = used > budget.saturating_add(AUTO_LOD_TIER3_OVER_BUDGET);
        let should_step_down = (self.tier == 0 && press_tier1)
            || (self.tier == 1 && press_tier2)
            || (self.tier == 2 && press_tier3);
        let down_frames = if self.tier == 2 { AUTO_LOD_TIER3_DOWN_FRAMES } else { AUTO_LOD_DOWN_FRAMES };
        let calm_now = match self.tier {
            3 => used <= budget,
            2 => used <= budget.saturating_sub(AUTO_LOD_RECOVER_TIER2_MARGIN),
            1 => used <= budget.saturating_sub(AUTO_LOD_RECOVER_TIER1_MARGIN),
            _ => false,
        };
        if should_step_down {
            self.calm = 0;
            self.hot += 1;
            if self.hot >= down_frames {
                self.hot = 0;
                self.tier += 1;
                return Some(Self::scale(self.tier));
            }
        } else if calm_now {
            self.hot = 0;
            self.calm += 1;
            if self.calm >= AUTO_LOD_UP_FRAMES {
                self.calm = 0;
                self.tier -= 1;
                return Some(Self::scale(self.tier));
            }
        } else {
            self.hot = 0;
            self.calm = 0;
        }
        None
    }
}

static AUTO_LOD: Mutex<AutoLod> = Mutex::new(AutoLod::NEW);

/// The pressure and the refusal count at its last step.
static PRESSURE: Mutex<(Pressure, u64)> = Mutex::new((Pressure::NEW, 0));

/// Steps the pressure once for the title's frame `frame`; called as the
/// frame begins (`crate::frame`). A second call for the same frame does
/// nothing.
pub(crate) fn pressure_tick(frame: u64) {
    let last = PRESSURE_FRAME.load(Relaxed);
    if last == frame || PRESSURE_FRAME.compare_exchange(last, frame, Relaxed, Relaxed).is_err() {
        return;
    }
    let Some((refused_total, used, budget)) = crate::pager::pressure_sample() else { return };
    let Ok(mut g) = PRESSURE.try_lock() else { return };
    let (p, seen) = &mut *g;
    let refused = refused_total.saturating_sub(*seen);
    *seen = refused_total;
    let a = crate::hostmem::now();
    let card_idx = crate::hostmem::Place::Card as usize;
    // FrameGen/Sharpen and tiny startup BVH scratch (< 1 MiB) can allocate
    // during the loading screen while `pool_mb` already climbs past ~2 GiB.
    // Gate `world_live` on real 3D world residency (`RayTracing >= 32 MiB`,
    // with a 3.2 GiB fallback only if RT is off) so pre-primed L3 never
    // decays to L0 before world spawn.
    let world_live = world_live_from(a.pools[Pool::RayTracing as usize][card_idx], used);
    let (card_over, card_hard_over, hard_over_frames, proactive_6gb) =
        figures().map_or((false, false, HARD_OVER_ESCALATE_FRAMES, false), |f| {
            let over = effective_used_with(f, a.free[card_idx]) > f.target();
            let proactive = streamline_vram_guard() && f.budget < STREAMLINE_GUARD_UNDER;
            if proactive && f.used > f.budget {
                if !CARD_OVER_BUDGET_GUARD.swap(true, Relaxed) {
                    tracing::info!(
                        card_mb = f.used >> 20,
                        budget_mb = f.budget >> 20,
                        "streaming pressure: 6 GB VRAM guard tightened mid-distance band 2 (near band 3 stays full)"
                    );
                }
            } else if (!proactive || f.used <= f.target()) && CARD_OVER_BUDGET_GUARD.swap(false, Relaxed) {
                tracing::info!(
                    card_mb = f.used >> 20,
                    target_mb = f.target() >> 20,
                    "streaming pressure: 6 GB VRAM guard relaxed mid-distance band 2 back to normal"
                );
            }
            let cutscene_now = crate::cutscene::prestream_active();
            if critical_over_triggered(proactive, cutscene_now, f.used, f.budget) {
                if !CARD_CRITICAL_OVER_GUARD.swap(true, Relaxed) {
                    tracing::info!(
                        card_mb = f.used >> 20,
                        budget_mb = f.budget >> 20,
                        cutscene = cutscene_now,
                        "streaming pressure: 6 GB VRAM guard enabled emergency 1-mip near-band relief to stop WDDM spill"
                    );
                }
            } else if critical_over_recovered(proactive, f.used, f.budget)
                && CARD_CRITICAL_OVER_GUARD.swap(false, Relaxed)
            {
                tracing::info!(
                    card_mb = f.used >> 20,
                    budget_mb = f.budget >> 20,
                    "streaming pressure: 6 GB VRAM guard restored near band 3 back to normal detail"
                );
            }
            let hard = if proactive {
                f.used > f.budget.saturating_sub(PROACTIVE_GUARD_MARGIN)
            } else {
                f.budget < SHARE_UNDER && fg_active() && f.used > f.budget.saturating_add(HARD_GUARD)
            };
            let frames = if proactive {
                HARD_OVER_ESCALATE_FRAMES_GUARD
            } else {
                HARD_OVER_ESCALATE_FRAMES
            };
            (over, hard, frames, proactive)
        });
    let pool_milli = if budget == 0 { 0 } else { (u128::from(used) * 1000 / u128::from(budget)) as u64 };
    if frame % SUMMARY_FRAMES == 0 {
        summary(p.level, used, budget, refused);
    }
    if proactive_6gb && !world_live {
        // Hold far-band thinning (`level = 3`, `[2, 2, 1, 0]` — near band stays
        // full, zero pool refusals) across the menu & world-loading screen so
        // menu idle frames never decay it back to 0 before the 3D world spawns.
        if p.level < CARD_HARD_OVER_MOST {
            p.level = CARD_HARD_OVER_MOST;
            p.card_escalated = true;
            p.hot = 0;
            p.calm = 0;
            p.hard_over = 0;
            PRESSURE_LEVEL.store(u64::from(CARD_HARD_OVER_MOST), Relaxed);
            tracing::info!(
                level = CARD_HARD_OVER_MOST,
                "streaming pressure: pre-primed far-band thinning for <7 GiB VRAM guard world load (near band stays full)"
            );
        } else {
            p.calm = 0;
        }
    } else if let Some(level) = p.step_with(Sample { refused, pool_milli, card_over, card_hard_over }, hard_over_frames) {
        PRESSURE_LEVEL.store(u64::from(level), Relaxed);
        tracing::info!(
            level,
            pool_mb = used >> 20,
            budget_mb = budget >> 20,
            refused,
            card_over,
            card_hard_over,
            "streaming pressure: far streamed textures thinned to level {level} of {MOST_PRESSURE} (0: as the title \
             chooses); the nearest keep their detail longest"
        );
    }
    drop(g);
    // The pool's budget follows a new scene's demand while the card has room
    // (`crate::pager` "The elastic budget"), outside the pressure's lock.
    // Ceiling sits at `budget - 128 MiB` (above `target`) so elastic growth
    // absorbs dense scene/crowd bursts without triggering streaming refusal
    // storms (level=4 skin/NPC mip starvation) while staying clear of WDDM paging.
    if let Some(f) = figures() {
        // #4684: if local VRAM peaked over budget and later subsided >= 128 MiB
        // below budget, re-assert Critical residency on card heaps so WDDM VidMm
        // promotes any demoted heaps back into local VRAM.
        static SAW_OVER_BUDGET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if f.used > f.budget {
            SAW_OVER_BUDGET.store(true, Relaxed);
        } else if f.used + (128 << 20) <= f.budget && SAW_OVER_BUDGET.swap(false, Relaxed) {
            if let Some(host) = crate::host::host_if_initialized() {
                crate::heaps::repromote_card_heaps(&host.device);
                tracing::info!(
                    card_mb = f.used >> 20,
                    budget_mb = f.budget >> 20,
                    "card memory: VRAM pressure subsided; repromoted card heaps to Critical residency"
                );
            }
        }
        let elastic_cap = if streamline_vram_guard() && f.budget < STREAMLINE_GUARD_UNDER {
            f.budget
        } else {
            f.budget.saturating_sub(128 << 20).max(f.target())
        };
        crate::pager::elastic_tick(effective_used_with(f, a.free[card_idx]), elastic_cap);
        if let Ok(mut lod) = AUTO_LOD.try_lock()
            && let Some(next_scale) = lod.step(proactive_6gb && world_live, f.used, f.budget, f.target())
        {
            AUTO_LOD_SCALE.store(next_scale.map_or(0, f32::to_bits), Relaxed);
            match next_scale {
                Some(scale) => tracing::info!(
                    scale,
                    card_mb = f.used >> 20,
                    budget_mb = f.budget >> 20,
                    "auto-LOD: 6 GB VRAM guard stepped object detail distance down to {:.0}%",
                    scale * 100.0
                ),
                None => tracing::info!(
                    card_mb = f.used >> 20,
                    target_mb = f.target() >> 20,
                    "auto-LOD: 6 GB VRAM guard restored object detail distance to user setting"
                ),
            }
        }
    }
}

/// Frames between two [`summary`] lines (about half a minute at 30).
const SUMMARY_FRAMES: u64 = 900;

/// Periodic process & host RAM/commit telemetry sampled once every 30 s for `summary`.
#[cfg(windows)]
fn host_memory_mb() -> [Option<u64>; 4] {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let mut process = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    let mut system = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: current process handle and properly sized output structs.
    let process_ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut process, process.cb) } != 0;
    let system_ok = unsafe { GlobalMemoryStatusEx(&mut system) } != 0;
    [
        process_ok.then_some(process.WorkingSetSize as u64 >> 20),
        process_ok.then_some(process.PagefileUsage as u64 >> 20),
        system_ok.then_some(system.ullAvailPhys >> 20),
        system_ok.then_some(system.ullAvailPageFile >> 20),
    ]
}

#[cfg(not(windows))]
fn host_memory_mb() -> [Option<u64>; 4] {
    [None; 4]
}

/// The card's memory in one line, in every build: the use against the
/// budget and target, the streamed textures' heaps and what they hold, the
/// compaction (`crate::mips` `compact`), the pool and the pressure. The
/// figures a run on a small card is judged by.
fn summary(level: u32, pool: u64, pool_budget: u64, refused: u64) {
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else { return };
    let (heaps, taken) = crate::texheap::blocks()
        .zip(crate::texheap::bytes())
        .map_or((0, 0), |([_, pooled, all], [_, taken])| (pooled, taken.saturating_sub(all.saturating_sub(pooled))));
    let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
    let a = crate::hostmem::now();
    let pools = a
        .largest(crate::hostmem::Place::Card)
        .iter()
        .map(|(pool, bytes)| format!("{pool:?} {}", mb(*bytes)))
        .collect::<Vec<_>>()
        .join(", ");
    let free = mb(a.free[crate::hostmem::Place::Card as usize]);
    let [card_copies, owned, taken_wc, uploaded] = crate::shadow::card_held();
    let [pieces, own_pieces, resting, large] = crate::pieces::held();
    let [buffer_heaps, tile_heaps, slab_heaps, rt_tile_heaps] = crate::heaps::card_census();
    tracing::info!(
        buffer_heaps = buffer_heaps[0],
        buffer_heaps_free_mb = mb(buffer_heaps[1]),
        buffer_heaps_largest_free_mb = mb(buffer_heaps[2]),
        tile_heaps = tile_heaps[0],
        tile_heaps_free_mb = mb(tile_heaps[1]),
        rt_tile_heaps = rt_tile_heaps[0],
        rt_tile_heaps_free_mb = mb(rt_tile_heaps[1]),
        slab_heaps = slab_heaps[0],
        slab_heaps_free_mb = mb(slab_heaps[1]),
        chunks_moved = crate::sparse::moved()[0],
        chunks_moved_mb = mb(crate::sparse::moved()[1]),
        "card memory heaps of placed buffers"
    );
    tracing::info!(
        copies_card_mb = mb(card_copies),
        copies_owned_mb = mb(owned),
        copies_taken_wc_mb = mb(taken_wc),
        copies_uploaded_mb = mb(uploaded),
        geometry_pieces_mb = mb(pieces),
        geometry_own_mb = mb(own_pieces),
        geometry_resting_mb = mb(resting),
        geometry_large_buffers = large,
        "card memory copies and geometry"
    );
    let [ram_mb, committed_mb, ram_free_mb, commit_free_mb] = host_memory_mb();
    tracing::info!(
        pools = %pools,
        free_in_layer_heaps_mb = free,
        in_no_pool_mb = mb(f.used.saturating_sub(a.total(crate::hostmem::Place::Card))),
        card_mb = mb(f.used),
        budget_mb = mb(f.budget),
        target_mb = mb(f.target()),
        heaps_mb = mb(heaps),
        taken_mb = mb(taken),
        kept_mb = mb(crate::mips::kept_bytes()),
        moved,
        moved_mb = mb(moved_bytes),
        dropped,
        no_room,
        pool_mb = mb(pool),
        pool_budget_mb = mb(pool_budget),
        refused,
        level,
        ram_mb,
        committed_mb,
        ram_free_mb,
        commit_free_mb,
        "card memory summary"
    );
}

/// The streaming pressure's level now, for the menu and the panel.
pub fn pressure_level() -> u32 {
    PRESSURE_LEVEL.load(Relaxed) as u32
}

/// The title's band choice is the layer's: [`ask_texture_drop`] reaches it.
pub fn texture_drop_placed() {
    TEXTURE_DROP_PLACED.store(true, Relaxed);
}

/// The texture detail's line for the menu: empty when it takes effect.
pub fn texture_drop_status() -> String {
    if TEXTURE_DROP_PLACED.load(Relaxed) {
        String::new()
    } else {
        larp_core::i18n::text("status.texture_drop_inactive").to_owned()
    }
}

/// Whether the card's last reported memory use is past its target.
pub(crate) fn over_target() -> bool {
    figures().is_some_and(|f| f.used > f.target())
}

/// Whether a `< 7 GiB` card with `LARP_STREAMLINE_VRAM_GUARD=1` is currently
/// over its target VRAM headroom. Used to pause speculative PSO prewarming so
/// `in_no_pool_mb` does not ratchet upward over long sessions while core drawn
/// pipelines stay 100% resident.
pub(crate) fn vram_guard_over_target() -> bool {
    figures().is_some_and(|f| streamline_vram_guard() && f.budget < STREAMLINE_GUARD_UNDER && f.used > f.target())
}

/// Whether a `< 7 GiB` card with `LARP_STREAMLINE_VRAM_GUARD=1` has crossed
/// its raw WDDM VRAM budget (`used > budget`). Gates tighter sparse idle
/// unmaps (250 ms), sparse compaction floor (16 MiB), and 1.5-block texheap
/// compaction strictly on guarded `<= 6 GB` cards without affecting `>= 8 GB`.
pub(crate) fn vram_guard_over_budget() -> bool {
    figures().is_some_and(|f| streamline_vram_guard() && f.budget < STREAMLINE_GUARD_UNDER && f.used > f.budget)
}

/// Whether transient `Pool::Bind` list scratch buffers should prefer PC
/// write-combined `Upload` heaps instead of local VRAM `GPU_UPLOAD` heaps.
/// Active on `< 7 GiB` GPUs with `LARP_STREAMLINE_VRAM_GUARD=1` (saving ~120-150 MB
/// of local VRAM with zero visual impact) or on any GPU already over its WDDM budget.
/// `>= 8 GB` GPUs under budget remain 100% on fast local `GPU_UPLOAD` VRAM.
pub(crate) fn prefer_pc_bind_scratch() -> bool {
    figures().is_some_and(|f| (streamline_vram_guard() && f.budget < STREAMLINE_GUARD_UNDER) || f.used > f.budget)
}

/// Whether the streamed textures' heaps may grow by `bytes`: the use, with
/// what those heaps grew by since the frame's look, stays at or under the
/// target. With no figures, they may.
pub(crate) fn may_grow(bytes: u64) -> bool {
    let (Some(f), at_look) = look() else { return true };
    let grown = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps.saturating_sub(at_look));
    f.used + grown + bytes <= f.target()
}

/// Hidden VRAM headroom reserved for Streamline/NGX Frame Generation buffers
/// and inputs on `< 10 GiB` cards when FG is active.
const FG_PLACEMENT_ROOM: u64 = 512 << 20;
const TIGHT_CARD_BUDGET: u64 = 6500 << 20;

fn fg_active() -> bool {
    crate::dlssfg::generated_each() > 0 || crate::dlssfg::asked_count() > 0 || crate::slfg::live()
}

fn placement_cap(budget: u64, fg_on: bool) -> u64 {
    if !fg_on || budget >= SHARE_UNDER {
        return budget / 10 * 8;
    }
    let share_num = if budget < TIGHT_CARD_BUDGET { 7 } else { 8 };
    (budget / 10 * share_num).saturating_sub(FG_PLACEMENT_ROOM)
}

/// Whether a copy of title memory of `bytes` may be made in the card's
/// memory instead of the PC's (`crate::shadow`): with it the use stays
/// under four fifths of the budget (or 70%/80% minus [`FG_PLACEMENT_ROOM`]
/// on `< 10 GiB` cards with Frame Generation active so hidden Streamline/NGX
/// buffers do not push local VRAM over the WDDM budget).
pub(crate) fn may_place(bytes: u64) -> bool {
    let Some(f) = figures() else { return true };
    let cap = placement_cap(f.budget, fg_active());
    let may = f.used + PLACED_SINCE.load(Relaxed) + bytes <= cap;
    if may {
        PLACED_SINCE.fetch_add(bytes, Relaxed);
    }
    may
}

/// Whether the host copies of the title's alias pool share memory as the
/// title's resources share pages (`crate::poolheap`): on a card whose
/// budget is under [`SHARE_UNDER`]. Sharing saves memory and nothing else,
/// so a card with room keeps a host copy of its own for each resource.
/// `LARP_ALIAS_SHARE=1` or `0` says it for the run, whatever the card.
pub(crate) fn share_pool() -> bool {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("LARP_ALIAS_SHARE").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    // By the first figures there are, and then for the run: the budget
    // moves while the title runs, and a pool laid out is not taken apart.
    static BY_BUDGET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    ASKED.unwrap_or_else(|| match BY_BUDGET.get() {
        Some(&share) => share,
        None => figures().is_some_and(|f| *BY_BUDGET.get_or_init(|| f.budget < SHARE_UNDER)),
    })
}

/// The budget under which the alias pool's host copies share memory
/// ([`share_pool`]): as a Series S, with a host copy each, the layer held
/// 9.4 to 9.7 GB on the card. (The system's budget is under the card's
/// size: a card of 10 GB has about 9.)
const SHARE_UNDER: u64 = 10 << 30;

/// The bytes [`may_place`] allowed since the last look at the system.
static PLACED_SINCE: AtomicU64 = AtomicU64::new(0);

// What was given up and what went past the target, since the last line.
const LOOKS: usize = 0;
const LOOKS_OVER: usize = 1;
/// Kept textures dropped for the target, and their bytes.
pub(crate) const KEPT_DROPPED: usize = 2;
pub(crate) const KEPT_DROPPED_BYTES: usize = 3;
/// Textures placed in a heap made past the target (no room in the heaps
/// there were), and textures larger than a heap, given one of their own.
pub(crate) const PAST_TARGET: usize = 4;
pub(crate) const OWN_HEAP: usize = 5;
/// Streamed textures placed; those of them placed on 4 KiB, and the bytes
/// that took less than the default alignment would have
/// (`crate::texheap`).
pub(crate) const PLACED: usize = 6;
pub(crate) const PLACED_SMALL: usize = 7;
pub(crate) const PLACED_SMALL_SAVED: usize = 8;
const COUNTS: usize = 9;

static COUNT: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];

/// Counts `n` of `what` (one of the constants above).
pub(crate) fn add(what: usize, n: u64) {
    COUNT[what].fetch_add(n, Relaxed);
}

/// The budget's part of the account's line (`crate::hostmem` `line`), with
/// `kept` bytes of kept textures and the account `a`; the counts are since
/// the last call.
pub(crate) fn line(a: &crate::hostmem::Account, kept: u64) -> String {
    let c: [u64; COUNTS] = std::array::from_fn(|i| COUNT[i].swap(0, Relaxed));
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else {
        return "; the card's budget: the system reports no figures, so nothing is bounded".to_owned();
    };
    let mut by = [0u64; CLASSES.len()];
    for (pool, bytes) in a.largest(crate::hostmem::Place::Card) {
        by[class(pool) as usize] += bytes;
    }
    // The kept textures are the streamed pool's cache; the heaps' free
    // space is nobody's.
    let kept = kept.min(by[Class::TitleDemand as usize]);
    by[Class::TitleDemand as usize] -= kept;
    by[Class::Cache as usize] += kept + a.free[crate::hostmem::Place::Card as usize];
    let named: u64 = by.iter().sum();
    by[Class::Required as usize] += f.used.saturating_sub(named);
    let classes = CLASSES.iter().map(|&(class, name)| format!("{name} {}", mb(by[class as usize]))).collect::<Vec<_>>().join(", ");
    let heaps = crate::texheap::blocks().map_or(String::new(), |[blocks, pooled, all]| {
        let taken = crate::texheap::bytes().map_or(0, |[_, taken]| taken.saturating_sub(all.saturating_sub(pooled)));
        let [moved, moved_bytes, kept, refused] = crate::mips::compacted();
        format!(
            "; the streamed textures' heaps: {blocks} of {} MB, {} MB of them taken, {} MB in heaps of one texture; \
             compacted since the start: {moved} textures moved ({} MB), {kept} kept ones dropped from sparse heaps, \
             {refused} moves with no room",
            mb(crate::texheap::block()),
            mb(taken),
            mb(all.saturating_sub(pooled)),
            mb(moved_bytes)
        )
    });
    format!(
        "; the card's budget: target {} of a budget of {}{}, the use {} it by {}; by class: {classes} (what no pool names \
         is with the required){heaps}; since the last line: {} of {} looks over the target, {} kept textures dropped for \
         it ({} MB), {} textures placed in a heap made past it, {} given a heap of their own; of {} streamed textures \
         placed {} on 4 KiB, {} MB less than at 64 KiB",
        mb(f.target()),
        mb(f.budget),
        if f.budget < f.system { " (--card-budget)" } else { "" },
        if f.used > f.target() { "over" } else { "under" },
        mb(f.used.abs_diff(f.target())),
        c[LOOKS_OVER],
        c[LOOKS],
        c[KEPT_DROPPED],
        mb(c[KEPT_DROPPED_BYTES]),
        c[PAST_TARGET],
        c[OWN_HEAP],
        c[PLACED],
        c[PLACED_SMALL],
        mb(c[PLACED_SMALL_SAVED]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRESSED: Sample = Sample { refused: 1000, pool_milli: 1000, card_over: false, card_hard_over: false };
    const CALM: Sample = Sample { refused: 0, pool_milli: 700, card_over: false, card_hard_over: false };

    fn run(p: &mut Pressure, s: Sample, frames: u32) -> Vec<u32> {
        (0..frames).filter_map(|_| p.step(s)).collect()
    }

    #[test]
    fn far_bands_are_thinned_first_and_the_nearest_last() {
        for level in 0..=MOST_PRESSURE {
            for band in 0..3 {
                assert!(adaptive_drop(level, band) >= adaptive_drop(level, band + 1), "level {level} band {band}");
            }
            if level < MOST_PRESSURE {
                for band in 0..=3 {
                    assert!(adaptive_drop(level, band) <= adaptive_drop(level + 1, band));
                }
            }
        }
        assert_eq!((0..=3).map(|b| adaptive_drop(0, b)).collect::<Vec<_>>(), [0, 0, 0, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(1, b)).collect::<Vec<_>>(), [1, 1, 0, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(2, b)).collect::<Vec<_>>(), [1, 1, 1, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(3, b)).collect::<Vec<_>>(), [2, 2, 1, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(MOST_PRESSURE, b)).collect::<Vec<_>>(), [2, 2, 2, 1]);
    }

    #[test]
    fn effective_used_is_continuous_and_monotonic_across_hard_guard() {
        const MB: u64 = 1 << 20;
        let budget = 5152 * MB;
        let free = 300 * MB;
        let mut prev = 0u64;
        for used_mb in (4600..=5200).step_by(8) {
            let f = Figures { budget, system: budget, used: used_mb * MB };
            let eff = effective_used_with(f, free);
            assert!(eff >= prev, "non-monotonic at {used_mb} MB: {eff} < {prev}");
            if used_mb * MB >= budget - HARD_GUARD {
                assert_eq!(eff, used_mb * MB);
            }
            prev = eff;
        }
    }

    #[test]
    fn a_card_with_room_is_never_thinned() {
        let mut p = Pressure::default();
        assert!(run(&mut p, CALM, 10_000).is_empty());
        assert!(
            run(&mut p, Sample { refused: 0, pool_milli: 950, card_over: false, card_hard_over: false }, 10_000)
                .is_empty()
        );
        assert_eq!(p.level, 0);
    }

    #[test]
    fn refusals_raise_fast_and_calm_lowers_slowly() {
        let mut p = Pressure::default();
        assert_eq!(run(&mut p, PRESSED, RAISE_FRAMES * MOST_PRESSURE), [1, 2, 3, 4]);
        // Held at the most.
        assert!(run(&mut p, PRESSED, 1000).is_empty());
        // Above CARD_OVER_MOST, recovers quickly back to CARD_OVER_MOST once refusals stop.
        assert_eq!(
            run(
                &mut p,
                Sample { refused: 0, pool_milli: 990, card_over: false, card_hard_over: false },
                LOWER_EMERGENCY_FRAMES * 2,
            ),
            [3, 2]
        );
        // At CARD_OVER_MOST, a full pool that takes what it asks for holds the level.
        assert!(
            run(&mut p, Sample { refused: 0, pool_milli: 990, card_over: false, card_hard_over: false }, 10_000)
                .is_empty()
        );
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES - 1), Vec::<u32>::new());
        assert_eq!(run(&mut p, CALM, 1), [1]);
        // The card past its target presses as refusals do.
        let mut q = Pressure::default();
        assert_eq!(
            run(&mut q, Sample { refused: 0, pool_milli: 500, card_over: true, card_hard_over: false }, RAISE_FRAMES),
            [1]
        );
    }

    #[test]
    fn the_card_past_its_target_thins_far_bands_only_and_holds() {
        const OVER: Sample = Sample { refused: 0, pool_milli: 500, card_over: true, card_hard_over: false };
        let mut p = Pressure::default();
        // Raised to the card's most and held there, however long.
        assert_eq!(run(&mut p, OVER, 100_000), (1..=CARD_OVER_MOST).collect::<Vec<_>>());
        // Refusals raise past it; the card past its target alone then
        // lowers back to its most, not below.
        let hot = Sample { refused: 5, pool_milli: 1000, card_over: true, card_hard_over: false };
        assert_eq!(run(&mut p, hot, RAISE_FRAMES * 2), [3, 4]);
        let levels = run(&mut p, OVER, 1_000_000);
        assert_eq!(levels.last(), Some(&CARD_OVER_MOST));
        assert!(levels.iter().all(|&l| l >= CARD_OVER_MOST));
    }

    #[test]
    fn sustained_hard_over_escalates_to_level_3_and_recovers_below_target() {
        const HARD: Sample = Sample { refused: 0, pool_milli: 750, card_over: true, card_hard_over: true };
        const MILD: Sample = Sample { refused: 0, pool_milli: 750, card_over: true, card_hard_over: false };
        let mut p = Pressure::default();
        // First reaches level 2 normally.
        assert_eq!(run(&mut p, HARD, RAISE_FRAMES * CARD_OVER_MOST), [1, 2]);
        // Holds level 2 until HARD_OVER_ESCALATE_FRAMES consecutive hard-over frames pass.
        assert!(run(&mut p, HARD, HARD_OVER_ESCALATE_FRAMES - 1).is_empty());
        assert_eq!(run(&mut p, HARD, 1), [3]);
        // Never raises to level 4 without refusals, and holds level 3 while still over target.
        assert!(run(&mut p, HARD, 10_000).is_empty());
        assert!(run(&mut p, MILD, 10_000).is_empty());
        assert_eq!(p.level, 3);
        // Once under target (`card_over: false`), recovers cleanly from 3 -> 2 in LOWER_EMERGENCY_FRAMES.
        assert!(run(&mut p, CALM, LOWER_EMERGENCY_FRAMES - 1).is_empty());
        assert_eq!(run(&mut p, CALM, 1), [2]);
    }

    #[test]
    fn guard_margin_covers_native_ngx_and_streamline_on_6gb_cards() {
        const MB: u64 = 1 << 20;
        let b6 = 5152 * MB;
        // 6 GB card with guard + FG (Native NGX or Streamline): 384 MiB cushion -> 4768 MB target.
        assert_eq!(guard_margin(b6, true, true), MARGIN_FG_6GB);
        assert_eq!(b6 - guard_margin(b6, true, true), 4768 * MB);
        // 6 GB card with guard + FG off: 256 MiB cushion.
        assert_eq!(guard_margin(b6, true, false), MARGIN_STREAMLINE_6GB);
        // Guard off or 8+ GB card: stock PR #5690 margin.
        assert_eq!(guard_margin(b6, false, true), (b6 / 32).max(MARGIN_LEAST));
        let b8 = 7300 * MB;
        assert_eq!(guard_margin(b8, true, true), (b8 / 32).max(MARGIN_LEAST));
        // Double-reserve credit math: 6 GB budget with 384 MiB guard margin
        // credits (384 - 160) = 224 MiB against reserve (322 MiB -> 98 MiB).
        let f6 = Figures { budget: b6, system: b6, used: 0 };
        let extra = MARGIN_FG_6GB.saturating_sub(MARGIN_LEAST);
        assert_eq!(f6.reserve().saturating_sub(extra), 98 * MB);
    }

    #[test]
    fn placement_cap_reserves_fg_headroom_only_on_small_cards_with_fg() {
        const MB: u64 = 1 << 20;
        // 6 GB card (5152 MB budget) with FG on: 70% - 512 MB.
        assert_eq!(placement_cap(5152 * MB, true), (5152 * MB / 10 * 7) - FG_PLACEMENT_ROOM);
        // 6 GB card with FG off: stock 80%.
        assert_eq!(placement_cap(5152 * MB, false), 5152 * MB / 10 * 8);
        // 8 GB card (7300 MB budget) with FG on: 80% - 512 MB.
        assert_eq!(placement_cap(7300 * MB, true), (7300 * MB / 10 * 8) - FG_PLACEMENT_ROOM);
        // 12 GB+ card (>= 10 GiB budget) with FG on: stock 80%.
        assert_eq!(placement_cap(11_000 * MB, true), 11_000 * MB / 10 * 8);
    }

    #[test]
    fn a_lowering_undone_soon_after_asks_for_a_longer_calm() {
        let mut p = Pressure::default();
        run(&mut p, PRESSED, RAISE_FRAMES * 2);
        assert_eq!(p.level, 2);
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES), [1]);
        // Pressed again at once: a bounce.
        assert_eq!(run(&mut p, PRESSED, RAISE_FRAMES), [2]);
        assert_eq!(p.bounces, 1);
        assert!(run(&mut p, CALM, LOWER_FRAMES * 2 - 1).is_empty());
        assert_eq!(run(&mut p, CALM, 1), [1]);
        // Bounces are bounded.
        for _ in 0..10 {
            run(&mut p, PRESSED, RAISE_FRAMES);
            run(&mut p, CALM, LOWER_FRAMES << MOST_BOUNCES);
        }
        assert!(p.bounces <= MOST_BOUNCES);
    }

    #[test]
    fn guard_mid_tight_thins_band_2_only_while_keeping_near_band_3_full() {
        assert_eq!(adaptive_drop_with_guard(3, 0, false), 2);
        assert_eq!(adaptive_drop_with_guard(3, 1, false), 2);
        assert_eq!(adaptive_drop_with_guard(3, 2, false), 1);
        assert_eq!(adaptive_drop_with_guard(3, 3, false), 0);

        assert_eq!(adaptive_drop_with_guard(3, 0, true), 2);
        assert_eq!(adaptive_drop_with_guard(3, 1, true), 2);
        assert_eq!(adaptive_drop_with_guard(3, 2, true), 2);
        assert_eq!(adaptive_drop_with_guard(3, 3, true), 0);
        // Does not alter levels 0-2.
        assert_eq!(adaptive_drop_with_guard(2, 2, true), 1);
    }

    #[test]
    fn auto_lod_steps_down_under_pressure_and_recovers_with_hysteresis() {
        const MB: u64 = 1 << 20;
        let budget = 5152 * MB;
        let target = 4768 * MB;
        let mut lod = AutoLod::NEW;
        // Inactive (e.g. >= 8 GB card): never triggers.
        for _ in 0..500 {
            assert_eq!(lod.step(false, 5400 * MB, budget, target), None);
        }
        // Normal VRAM below budget + 32 MiB (5184 MB) must NEVER trigger Auto-LOD pop-out.
        for _ in 0..500 {
            assert_eq!(lod.step(true, 5140 * MB, budget, target), None);
        }
        // Step 0 -> 1 (0.85) only after AUTO_LOD_DOWN_FRAMES above budget + 32 MiB (5184 MB).
        for _ in 0..(AUTO_LOD_DOWN_FRAMES - 1) {
            assert_eq!(lod.step(true, 5200 * MB, budget, target), None);
        }
        assert_eq!(lod.step(true, 5200 * MB, budget, target), Some(Some(0.85)));
        // Holds 0.85 if VRAM stays between budget - 96 MiB (5056 MB) and budget + 96 MiB (5248 MB).
        for _ in 0..500 {
            assert_eq!(lod.step(true, 5180 * MB, budget, target), None);
        }
        // Step 1 -> 2 (0.75) only on hard spill above budget + 96 MiB (5248 MB).
        for _ in 0..(AUTO_LOD_DOWN_FRAMES - 1) {
            assert_eq!(lod.step(true, 5260 * MB, budget, target), None);
        }
        assert_eq!(lod.step(true, 5260 * MB, budget, target), Some(Some(0.75)));
        // Step 2 -> 3 (0.65) on critical spill above budget + 192 MiB (5344 MB) after 90 frames.
        for _ in 0..(AUTO_LOD_TIER3_DOWN_FRAMES - 1) {
            assert_eq!(lod.step(true, 5360 * MB, budget, target), None);
        }
        assert_eq!(lod.step(true, 5360 * MB, budget, target), Some(Some(0.65)));
        // Recovers 0.65 -> 0.75 once back at or below budget (5152 MB) for AUTO_LOD_UP_FRAMES.
        for _ in 0..(AUTO_LOD_UP_FRAMES - 1) {
            assert_eq!(lod.step(true, 5140 * MB, budget, target), None);
        }
        assert_eq!(lod.step(true, 5140 * MB, budget, target), Some(Some(0.75)));
        // Recovers 0.75 -> 0.85 after AUTO_LOD_UP_FRAMES below budget - 96 MiB (5056 MB).
        for _ in 0..(AUTO_LOD_UP_FRAMES - 1) {
            assert_eq!(lod.step(true, 5040 * MB, budget, target), None);
        }
        assert_eq!(lod.step(true, 5040 * MB, budget, target), Some(Some(0.85)));
        // Recovers 0.85 -> None after AUTO_LOD_UP_FRAMES below budget - 96 MiB (5056 MB).
        for _ in 0..(AUTO_LOD_UP_FRAMES - 1) {
            assert_eq!(lod.step(true, 5040 * MB, budget, target), None);
        }
        assert_eq!(lod.step(true, 5040 * MB, budget, target), Some(None));
    }

    #[test]
    fn emergency_near_band_relief_drops_relative_to_user_texture_detail() {
        // Default user texture detail (0): emergency drops band 3 to 1.
        assert_eq!(band_drop_for(0, 3, 3, true, false), 0);
        assert_eq!(band_drop_for(0, 3, 3, true, true), 1);
        // Recommended 6 GB setting (1 level down): emergency drops band 3 from 1 -> 2 (fixes no-op bug).
        assert_eq!(band_drop_for(1, 3, 3, true, false), 1);
        assert_eq!(band_drop_for(1, 3, 3, true, true), 2);
        // Already at max (2 levels down): stays capped at MOST_TEXTURE_DROP (2).
        assert_eq!(band_drop_for(2, 3, 3, true, true), 2);
        // Does not touch near band below level 3.
        assert_eq!(band_drop_for(1, 2, 3, true, true), 1);
    }

    #[cfg(windows)]
    #[test]
    fn summary_samples_process_and_system_memory() {
        let [ram, committed, ram_free, commit_free] = host_memory_mb();
        assert!(ram.is_some_and(|mb| mb > 0));
        assert!(committed.is_some());
        assert!(ram_free.is_some());
        assert!(commit_free.is_some());
    }
}