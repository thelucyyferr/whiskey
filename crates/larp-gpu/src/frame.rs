//! Frame pacing: the title sets a frame interval and waits for each frame
//! to begin. Event clocks start together and share an interval, while a missed
//! blocking wait can rebase its own clock (`LARP_FLIP_REBASE`, default ON) so
//! a late frame returns immediately and the next tick is a full interval away
//! without forcing a short catch-up frame. Each event kind (origin, vblank,
//! flip) happens once per tick, so two waits for the same kind never end on
//! the same tick: the title polls the origin with "token on time-out"
//! (starting its next frame at once) and is paced by a blocking wait for the
//! flip before each present.
//!
//! shortcut: event offsets are ignored (every event is at the tick); tie
//! the clock to presentation if a title paces by them.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::object::{HRESULT, S_FALSE, S_OK, This};

/// What a wait returns when its time is up first.
const TIMEOUT: HRESULT = S_FALSE;
/// The frame-origin event: the one that starts frames and makes tokens.
const ORIGIN: u32 = 0;
/// Make the frame's token even if the wait times out (the title starts the
/// frame early).
const TOKEN_ON_TIMEOUT: u32 = 2;
const SIXTIETH: Duration = Duration::from_micros(16_667);
/// Final spin-wait margin before a frame-wait deadline (`1.5 ms`), absorbing
/// Windows `sleep()` timer overshoot (~0.5–1.5 ms) for smooth 30/40/60/120 FPS
/// cap frame pacing without burning CPU when `wait == 0`.
const SPIN_MARGIN: Duration = Duration::from_micros(1500);

/// Splits a wait duration into `(coarse_sleep, spin_tail)`: returns
/// `(ZERO, ZERO)` for zero waits (zero overhead when GPU-bound/uncapped),
/// otherwise sleeps up to [`SPIN_MARGIN`] before the deadline and spins the
/// remaining tail.
fn sleep_spin_split(wait: Duration) -> (Duration, Duration) {
    if wait.is_zero() {
        return (Duration::ZERO, Duration::ZERO);
    }
    if wait > SPIN_MARGIN {
        (wait - SPIN_MARGIN, SPIN_MARGIN)
    } else {
        (Duration::ZERO, wait)
    }
}

/// Measure actual blocking against the original deadline, absorbing coarse sleep overshoot.
fn wait_until(
    deadline: Instant,
    mut now: impl FnMut() -> Instant,
    sleep: impl FnOnce(Duration),
) -> (Duration, Duration) {
    let began = now();
    let (coarse, _) = sleep_spin_split(deadline.saturating_duration_since(began));
    if !coarse.is_zero() {
        sleep(coarse);
    }
    let mut end = began;
    if end < deadline {
        end = now();
        while end < deadline {
            std::hint::spin_loop();
            end = now();
        }
    }
    (end.saturating_duration_since(began), end.saturating_duration_since(deadline))
}

#[derive(Clone, Copy)]
struct Clock {
    start: Instant,
    /// The tick number at `start` (ticks go on across interval changes).
    first: u64,
}

/// Each event kind tracks its own phase while sharing the active interval.
struct Timer {
    interval: Duration,
    clocks: [Clock; LAST.len()],
}

impl Timer {
    fn new(start: Instant, interval: Duration, first: u64) -> Self {
        Self { interval, clocks: [Clock { start, first }; LAST.len()] }
    }
}

#[derive(Default)]
struct FrameClock {
    timer: Option<Timer>,
    configured_fps: Option<u32>,
}

static CLOCK: Mutex<FrameClock> = Mutex::new(FrameClock {
    timer: None,
    configured_fps: None,
});
static FRAME: AtomicU64 = AtomicU64::new(0);

/// Remember the effective frame-rate cap from `settings.ini` / `LARP_FRAME_RATE`
/// so a title display commit requesting `60 Hz` (`16_667 us`) preserves a
/// configured `40` or `120` FPS cap instead of falling back to `60`.
pub fn configure_fps(fps: Option<u32>) {
    clock().configured_fps = fps.filter(|&f| f > 0);
}

/// The interval of a cap of `fps` frames a second (> 0), rounded to the
/// nearest microsecond (`8_333 us` at `120`).
fn interval_of(fps: u32) -> Duration {
    Duration::from_micros((1_000_000u64 + u64::from(fps) / 2) / u64::from(fps))
}

impl FrameClock {
    fn timer_at(&mut self, now: Instant) -> &mut Timer {
        self.timer.get_or_insert_with(|| Timer::new(now, SIXTIETH, 0))
    }

    fn restart(&mut self, interval: Duration) {
        let first = LAST
            .iter()
            .map(|t| t.load(Ordering::Relaxed))
            .max()
            .unwrap_or(0);
        self.timer = Some(Timer::new(Instant::now(), interval, first));
    }

    fn effective_interval_us(&self, asked_us: u32) -> Duration {
        match (asked_us, self.configured_fps) {
            (16_667, Some(40)) => Duration::from_micros(25_000),
            (16_667, Some(fps)) if fps > 60 => interval_of(fps),
            (0, _) => SIXTIETH,
            (us, _) => Duration::from_micros(u64::from(us)),
        }
    }

    fn apply_title_interval(&mut self, asked_us: u32) -> Duration {
        let interval = self.effective_interval_us(asked_us);
        if self.timer.as_ref().is_none_or(|t| t.interval != interval) {
            self.restart(interval);
        }
        interval
    }
}

fn clock() -> std::sync::MutexGuard<'static, FrameClock> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Device method: a frame every `length` microseconds. The period is how
/// many intervals a frame may take to reach the display (pipeline depth),
/// not part of the rate.
pub(crate) extern "system" fn set_interval(
    _: This,
    _output: This,
    length: u32,
    _period: u32,
    _flags: u32,
) -> HRESULT {
    let interval = clock().apply_title_interval(length);
    tracing::info!(?interval, asked_us = length, "frame interval: asked by the title");
    S_OK
}

/// Device method: events are scheduled at every tick.
pub(crate) extern "system" fn schedule(
    _: This,
    _kind: u32,
    _offset: u32,
    _list: *const u8,
    _flags: u32,
) -> HRESULT {
    S_OK
}

/// Frames begun so far (frame waits that ended).
pub fn current() -> u64 {
    FRAME.load(Ordering::Relaxed)
}

/// Per event kind (origin, vblank, flip and later kinds): the last tick a
/// wait for it ended on.
static LAST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn parse_flip_rebase(value: Option<&str>) -> bool {
    !value.is_some_and(|v| {
        let v = v.trim();
        v == "0"
            || v.eq_ignore_ascii_case("off")
            || v.eq_ignore_ascii_case("false")
            || v.eq_ignore_ascii_case("no")
    })
}

fn flip_rebase() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| parse_flip_rebase(std::env::var("LARP_FLIP_REBASE").ok().as_deref()))
}

fn parse_catch_up(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.trim() == "1")
}

fn catch_up() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        let enabled = parse_catch_up(std::env::var("LARP_FRAME_CATCH_UP").ok().as_deref());
        if enabled {
            tracing::info!(
                "frame pacing: LARP_FRAME_CATCH_UP=1, short waits can take the latest missed tick"
            );
        }
        enabled
    })
}

#[derive(Clone, Copy)]
struct Pacing {
    rebase: bool,
    catch_up: bool,
}

#[derive(Debug)]
struct Plan {
    tick: u64,
    poll: bool,
    hr: HRESULT,
    target: Duration,
    planned: Duration,
}

fn plan(
    elapsed: Duration,
    interval: Duration,
    first: u64,
    last: u64,
    limit: Duration,
    pacing: Pacing,
) -> Option<Plan> {
    let period = interval.as_nanos().max(1);
    let poll = limit < interval;
    let after = last.checked_add(1)?;
    let next = first
        .checked_add(u64::try_from(elapsed.as_nanos() / period).ok()?)?
        .checked_add(1)?
        .max(after);
    let at = u128::from(next - first).checked_mul(period)?;
    let remaining = at.saturating_sub(elapsed.as_nanos());
    // By default even a missed tick requires enough time to reach the next one.
    // Opted-in polls (`LARP_FRAME_CATCH_UP=1`) can take the latest passed tick once.
    let (tick, hr, planned) = if next > after && (pacing.catch_up || limit.as_nanos() >= remaining)
    {
        (next - 1, S_OK, Duration::ZERO)
    } else if remaining > limit.as_nanos() {
        (next, TIMEOUT, limit)
    } else {
        (next, S_OK, Duration::from_nanos(u64::try_from(remaining).ok()?))
    };
    Some(Plan { tick, poll, hr, target: elapsed.checked_add(planned)?, planned })
}

impl Clock {
    /// A late blocking frame wait returns immediately, then rebases its own
    /// clock so the next tick is a full interval away instead of forcing a
    /// clipped catch-up frame (which otherwise destabilizes Reflex & FG pacing).
    fn plan_with_rebase(
        &mut self,
        now: Instant,
        interval: Duration,
        last: u64,
        limit: Duration,
        pacing: Pacing,
    ) -> Plan {
        let elapsed = now.saturating_duration_since(self.start);
        let Some(p) = plan(elapsed, interval, self.first, last, limit, pacing) else {
            return Plan {
                tick: last,
                poll: limit < interval,
                hr: TIMEOUT,
                target: elapsed,
                planned: Duration::ZERO,
            };
        };
        if pacing.rebase && !p.poll && p.hr == S_OK && p.planned.is_zero() {
            self.start = now;
            self.first = p.tick;
        }
        p
    }
}

fn issues_token(kind: u32, hr: HRESULT, flags: u32) -> bool {
    kind == ORIGIN && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0)
}

/// Device method: blocks until the next tick (or the time-out); an origin
/// wait then hands out the new frame's token. Other events keep the token
/// the title passes. Each kind keeps its phase between missed blocking waits.
pub(crate) extern "system" fn wait(
    _: This,
    kind: u32,
    timeout_ms: u32,
    _list: *const u8,
    flags: u32,
    token: *mut u64,
) -> HRESULT {
    larp_tracy::title_thread_name("title: waits for frame events");
    let _zones = crate::submitzones::enter(crate::submitzones::Place::FrameWait);
    let limit = Duration::from_millis(u64::from(timeout_ms));
    let pacing = Pacing { rebase: flip_rebase(), catch_up: catch_up() };
    let index = (kind as usize).min(LAST.len() - 1);
    let (start, plan) = {
        let mut clock = clock();
        let now = Instant::now();
        let timer = clock.timer_at(now);
        let interval = timer.interval;
        let c = &mut timer.clocks[index];
        let previous = LAST[index].load(Ordering::Relaxed);
        (c.start, c.plan_with_rebase(now, interval, previous, limit, pacing))
    };
    let Plan { tick, poll, mut hr, target, planned } = plan;
    let _timed = crate::framewaits::call(if poll {
        crate::framewaits::Call::EventPoll
    } else {
        crate::framewaits::Call::EventWait
    });
    let (blocked, _late) = if planned.is_zero() {
        (Duration::ZERO, Duration::ZERO)
    } else if let Some(deadline) = start.checked_add(target) {
        if kind != ORIGIN && !poll {
            crate::reflex::submit_end_before_pace();
        }
        wait_until(deadline, Instant::now, std::thread::sleep)
    } else {
        hr = TIMEOUT;
        (Duration::ZERO, Duration::ZERO)
    };
    if hr == S_OK {
        LAST[index].fetch_max(tick, Ordering::Relaxed);
    }
    let wait_us = blocked.as_micros() as u64;
    crate::framewaits::slept(wait_us);
    #[cfg(feature = "diagnostics")]
    {
        use crate::copystat::{C, add};
        add(C::PaceWaits, 1);
        add(C::PaceUs, wait_us);
    }
    // A frame begun on a time-out takes no tick: its flip still does.
    if issues_token(kind, hr, flags) {
        // Tokens count frames (consecutive), not ticks.
        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        // The title's frame as it begins one: the origin event's new token.
        larp_tracy::frame_mark_named!("title frame (origin event)");
        crate::host::tick();
        crate::cardmem::pressure_tick(frame);
        crate::pipeline::sweep_lru(frame);
        crate::stall::start();
        crate::reflex::submit_begin();
        if !token.is_null() {
            // SAFETY: checked non-null; the title passes its token.
            unsafe { token.write(frame) };
        }
    }
    #[cfg(feature = "diagnostics")]
    tracing::trace!(
        kind,
        timeout_ms,
        flags,
        hr,
        tick,
        planned_us = planned.as_micros() as u64,
        blocked_us = wait_us,
        late_us = _late.as_micros() as u64,
        frame = current(),
        "frame wait: returned"
    );
    hr
}

/// Device method: no statistics are kept, so none are returned.
pub(crate) extern "system" fn statistics(
    _: This,
    _token: u64,
    _kinds: u32,
    count: *mut u32,
    _out: *mut u8,
) -> HRESULT {
    if !count.is_null() {
        // SAFETY: checked non-null.
        unsafe { count.write(0) };
    }
    S_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACED: Pacing = Pacing { rebase: true, catch_up: false };

    #[test]
    fn sleep_spin_split_keeps_zero_overhead_and_caps_spin_tail_at_1500us() {
        assert_eq!(sleep_spin_split(Duration::ZERO), (Duration::ZERO, Duration::ZERO));
        assert_eq!(
            sleep_spin_split(Duration::from_micros(500)),
            (Duration::ZERO, Duration::from_micros(500))
        );
        assert_eq!(sleep_spin_split(SPIN_MARGIN), (Duration::ZERO, SPIN_MARGIN));
        assert_eq!(
            sleep_spin_split(Duration::from_micros(16_667)),
            (Duration::from_micros(16_667 - 1500), SPIN_MARGIN)
        );
    }

    #[test]
    fn parse_flip_rebase_defaults_on_except_explicit_opt_out() {
        assert!(parse_flip_rebase(None));
        for value in ["1", "on", "true", "", "unknown"] {
            assert!(parse_flip_rebase(Some(value)), "{value:?}");
        }
        for value in ["0", "off", "OFF", "false", "FALSE", "no", " off "] {
            assert!(!parse_flip_rebase(Some(value)), "{value:?}");
        }
    }

    #[test]
    fn missed_blocking_wait_rebases_clock_without_short_catchup_frame() {
        let start = Instant::now();
        let interval = interval_of(30);
        let mut c = Clock { start, first: 0 };
        let late = start + Duration::from_millis(77);
        let p = c.plan_with_rebase(late, interval, 0, interval, PACED);
        assert_eq!((p.tick, p.hr, p.planned), (2, S_OK, Duration::ZERO));
        assert_eq!((c.start, c.first), (late, 2));
        let p = c.plan_with_rebase(late + Duration::from_millis(10), interval, p.tick, interval, PACED);
        assert_eq!((p.tick, p.hr, p.planned), (3, S_OK, Duration::from_micros(23_333)));
        assert_eq!(c.start + p.target, late + interval);
    }

    #[test]
    fn missed_ticks_with_short_timeouts_require_explicit_opt_in() {
        let ms = Duration::from_millis;
        for (value, enabled) in [
            (None, false),
            (Some("0"), false),
            (Some("true"), false),
            (Some(""), false),
            (Some("1"), true),
            (Some(" 1 "), true),
        ] {
            let pacing = Pacing { catch_up: parse_catch_up(value), ..PACED };
            for (t, limit) in [(19, 0), (12, 5)] {
                let p = plan(ms(t), ms(10), 0, 0, ms(limit), pacing).unwrap();
                assert!(p.poll);
                if enabled {
                    assert_eq!((p.tick, p.hr, p.planned, p.target), (1, S_OK, ms(0), ms(t)));
                } else {
                    assert_eq!(
                        (p.tick, p.hr, p.planned, p.target),
                        (2, TIMEOUT, ms(limit), ms(t + limit))
                    );
                }
            }
        }
    }

    #[test]
    fn rebasing_flip_does_not_shift_origin_clock() {
        let mut clock = FrameClock::default();
        let start = Instant::now();
        let late = start + Duration::from_millis(20);
        let flip = &mut clock.timer_at(start).clocks[2];
        let p = flip.plan_with_rebase(late, SIXTIETH, 0, SIXTIETH, PACED);
        assert_eq!((p.tick, flip.start, flip.first), (1, late, 1));
        assert_eq!(clock.apply_title_interval(16_667), SIXTIETH);
        for kind in [ORIGIN as usize, 1] {
            let other = &mut clock.timer_at(late).clocks[kind];
            assert_eq!((other.start, other.first), (start, 0));
            let p = other.plan_with_rebase(late, SIXTIETH, 1, SIXTIETH, PACED);
            assert_eq!(other.start + p.target, start + SIXTIETH * 2);
        }
        assert_eq!(clock.timer_at(late).clocks[2].start, late);
    }

    #[test]
    fn configured_120_and_40_survive_60hz_title_commit() {
        let mut fc = FrameClock { timer: None, configured_fps: Some(120) };
        assert_eq!(fc.effective_interval_us(16_667), interval_of(120));
        fc.configured_fps = Some(40);
        assert_eq!(fc.effective_interval_us(16_667), Duration::from_micros(25_000));
        fc.configured_fps = None;
        assert_eq!(fc.effective_interval_us(16_667), SIXTIETH);
    }
}
