//! First-person base FOV at the title's final camera handoff (build 1.0.2.1).
//!
//! Adjusts only the single active first-person gameplay camera's vertical FOV
//! using a constant horizontal 16:9 magnification ratio (60..=120 degrees) so
//! aiming/zoom easing keeps its natural ratio.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use larp_loader::callhook::{self, Regs};

const BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
const PUBLISH_CALL: usize = 0x00c6_cb20;
const PUBLISH: usize = 0x00f5_1cb0;
const STACK_FRAME: usize = 0x1d0;
const FOV: usize = 0x50;
const VIEW_STATE: usize = 0x0507_3c20;
const VIEW_VTABLE: usize = 0x065b_7d70;
const VIEW_MODE: usize = 0x98;
const GAMEPLAY_VTABLE: usize = 0x065b_6020;
const GAMEPLAY: usize = 0x099f_ece8;
const DIRECTOR: usize = 0x098c_14e8;
const DIRECTORS: usize = 0x098c_14f4;
const CAMERA: usize = 0x098c_1580;
const CAMERA_CLASS: usize = 0x098c_1590;
const CAMERAS: usize = 0x098c_15b4;

static BASE: AtomicUsize = AtomicUsize::new(0);
const MIN_HORIZONTAL: f32 = 60.0;
const MAX_HORIZONTAL: f32 = 120.0;

fn trace_lens() -> bool {
    static TRACE: OnceLock<bool> = OnceLock::new();
    *TRACE.get_or_init(|| std::env::var("LARP_TRACE_FOV").as_deref() == Ok("1"))
}

fn adjusted(native: f32, horizontal: f32) -> Option<f32> {
    if !(MIN_HORIZONTAL..=MAX_HORIZONTAL).contains(&horizontal) || !(1.0..=130.0).contains(&native) {
        return None;
    }
    let half_tan = |degrees: f32| (f64::from(degrees).to_radians() * 0.5).tan();
    let scale = half_tan(horizontal) * (9.0 / 16.0) / half_tan(54.0);
    let vertical = (2.0 * (half_tan(native) * scale).atan()).to_degrees() as f32;
    (1.0..=130.0).contains(&vertical).then_some(vertical)
}

#[derive(Clone, Copy)]
struct Selection {
    gameplay: usize,
    director: usize,
    directors: u32,
    camera: usize,
    cameras: u32,
    class: u32,
}

impl Selection {
    fn gameplay_only(self) -> bool {
        self.directors == 1
            && self.gameplay != 0
            && self.director == self.gameplay
            && self.cameras == 1
            && self.camera != 0
            && matches!(self.class, 0x1f13_c983 | 0xa2e9_2989)
    }

    /// # Safety
    /// Live gameplay selection with its director and a live or null view.
    unsafe fn lens(self, base: usize, view: usize) -> Option<f32> {
        let director = self.director;
        unsafe {
            if (director as *const usize).read() != base + GAMEPLAY_VTABLE
                || ((director + 0x258) as *const u32).read() != 1
                || ((director + 0x25e) as *const u8).read() != 0
                || ((director + 0x238) as *const usize).read() != self.camera
                || ((director + 0x910) as *const usize).read() != self.camera
            {
                return None;
            }
            if view == 0
                || (view as *const usize).read() != base + VIEW_VTABLE
                || ((view + VIEW_MODE) as *const u32).read() != 2
            {
                return None;
            }
            Some(((director + 0x180 + FOV) as *const f32).read())
        }
    }
}

unsafe fn gameplay_lens(base: usize) -> Option<f32> {
    let selected = unsafe {
        Selection {
            gameplay: ((base + GAMEPLAY) as *const usize).read(),
            director: ((base + DIRECTOR) as *const usize).read(),
            directors: ((base + DIRECTORS) as *const u32).read(),
            camera: ((base + CAMERA) as *const usize).read(),
            cameras: ((base + CAMERAS) as *const u32).read(),
            class: ((base + CAMERA_CLASS) as *const u32).read(),
        }
    };
    if !selected.gameplay_only() {
        return None;
    }
    let view_state = unsafe { std::mem::transmute::<usize, extern "C" fn() -> usize>(base + VIEW_STATE) };
    unsafe { selected.lens(base, view_state()) }
}

fn apply(lens: &mut f32, native: f32, horizontal: f32) {
    if lens.to_bits() == native.to_bits()
        && let Some(value) = adjusted(native, horizontal)
    {
        *lens = value;
    }
}

unsafe extern "C" fn before_publish(regs: *mut Regs) {
    let Some(horizontal) = larp_hle::firstperson::fov() else {
        return;
    };
    if !larp_hle::firstperson::on() {
        return;
    }
    let base = BASE.load(Ordering::Acquire);
    let regs = unsafe { &*regs };
    let caller_sp = std::ptr::addr_of!(regs.ret) as usize + size_of::<u64>();
    if base == 0
        || regs.ret as usize != base + PUBLISH_CALL + 5
        || regs.rcx as usize != caller_sp + STACK_FRAME
    {
        return;
    }
    if let Some(native) = unsafe { gameplay_lens(base) } {
        let lens = unsafe { &mut *((regs.rcx as usize + FOV) as *mut f32) };
        let before = *lens;
        apply(lens, native, horizontal);
        if trace_lens() {
            static FRAMES: AtomicUsize = AtomicUsize::new(0);
            let n = FRAMES.fetch_add(1, Ordering::Relaxed);
            if n < 3 || n.is_multiple_of(30) {
                tracing::info!(
                    "first-person FOV: frame={n} requested={horizontal} native={native:.3} input={before:.3} output={lens:.3}"
                );
            }
        }
    }
}

/// Installs the first-person FOV camera handoff hook for build 1.0.2.1.
///
/// # Safety
/// `base` is the mapped title image identified by `hash`, still idle.
pub(super) unsafe fn install(hash: &str, base: usize) {
    if base == 0 || !hash.eq_ignore_ascii_case(BUILD) {
        return;
    }
    const CHECKS: &[(usize, &[u8])] = &[
        (PUBLISH_CALL - 8, &[0x48, 0x8d, 0x8c, 0x24, 0xd0, 1, 0, 0]),
        (0x00f5_202a, &[0xe8, 0x81, 0xd8, 0x45, 0x04]),
        (0x053a_fac5, &[0xc5, 0xfa, 0x11, 0x41, 0x50]),
        (VIEW_STATE, &[0x48, 0x83, 0xec, 0x28, 0xe8, 0xa7, 0, 0, 0]),
    ];
    for &(rva, expected) in CHECKS {
        if unsafe { std::slice::from_raw_parts((base + rva) as *const u8, expected.len()) } != expected {
            tracing::warn!("first-person FOV disabled: unexpected code at title+{rva:#x}");
            return;
        }
    }
    match unsafe { callhook::redirect_call(base + PUBLISH_CALL, base + PUBLISH, before_publish) } {
        Ok(()) => {
            BASE.store(base, Ordering::Release);
            tracing::debug!("first-person FOV: camera handoff at title+{PUBLISH_CALL:#x}");
        }
        Err(e) => tracing::warn!("first-person FOV disabled: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjusted_fov_scales_within_safe_bounds() {
        let v90 = adjusted(54.0, 90.0).expect("90 deg");
        assert!(v90 > 54.0 && v90 < 65.0, "v90={v90}");
        let v110 = adjusted(54.0, 110.0).expect("110 deg");
        assert!(v110 > v90 && v110 < 95.0, "v110={v110}");
        assert_eq!(adjusted(54.0, 50.0), None);
        assert_eq!(adjusted(54.0, 130.0), None);
    }
}
