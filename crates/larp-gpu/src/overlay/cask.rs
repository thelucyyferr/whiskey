//! **Cask Reserve** modular bento in-game HUD renderer for Whiskey:
//! anti-aliased SDF rounded cards, 4-corner Whiskey theme gradients,
//! supersampled Windows GDI typography (`Segoe UI` & tabular `Consolas`),
//! frametime gradient graphs, rounded segmented VRAM pool bars, and a clean
//! pipeline compilation banner (without any monogram badge).
//!
//! Draws on the CPU (worker thread at 4 Hz for F9; on change for banners) into
//! float32 premultiplied RGBA and emits straight RGBA8 for D3D12 alpha blending
//! plus an opaque RGB fallback.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::panels::{self, PanelTheme};
use super::{Picture, Tone};

const FG_PRIMARY: [u8; 3] = [245, 240, 232];
const FG_SOFT: [u8; 3] = [220, 212, 203];
const FG_MUTED: [u8; 3] = [164, 154, 144];
const FG_OK: [u8; 3] = [74, 222, 128];
const FG_WARN: [u8; 3] = [251, 191, 36];
const FG_DANGER: [u8; 3] = [251, 113, 133];
const FG_DANGER_SOFT: [u8; 3] = [254, 202, 202];

/// Typography family rendered via supersampled Windows GDI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Face {
    Sans,
    Mono,
}

impl Face {
    fn win_name(self) -> &'static str {
        match self {
            Face::Sans => "Segoe UI",
            Face::Mono => "Consolas",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Align {
    Left,
    Center,
    Right,
}

/// Premultiplied float32 RGBA canvas for artifact-free compositing of nested
/// translucent cards, anti-aliased SDF borders, and supersampled text.
struct Canvas {
    w: u32,
    h: u32,
    /// Premultiplied `[r, g, b, a]` in `0.0..=1.0`.
    px: Vec<[f32; 4]>,
    shadow_strength: f32,
}

impl Canvas {
    fn new(w: u32, h: u32, opacity: f32) -> Self {
        let w = w.max(1);
        let h = h.max(1);
        // Stronger text halo at low panel opacity so text stays legible over bright skies.
        let shadow_strength = if opacity < 0.45 { 0.85 } else { 0.42 };
        Self { w, h, px: vec![[0.0; 4]; (w * h) as usize], shadow_strength }
    }

    #[inline]
    fn put(&mut self, x: i32, y: i32, rgb: [u8; 3], alpha: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || alpha <= 0.0005 {
            return;
        }
        let a = alpha.min(1.0);
        let inv = 1.0 - a;
        let idx = (y as u32 * self.w + x as u32) as usize;
        let d = &mut self.px[idx];
        d[0] = (f32::from(rgb[0]) / 255.0) * a + d[0] * inv;
        d[1] = (f32::from(rgb[1]) / 255.0) * a + d[1] * inv;
        d[2] = (f32::from(rgb[2]) / 255.0) * a + d[2] * inv;
        d[3] = a + d[3] * inv;
    }

    #[inline]
    fn put_f(&mut self, x: i32, y: i32, rgb: [f32; 3], alpha: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || alpha <= 0.0005 {
            return;
        }
        let a = alpha.min(1.0);
        let inv = 1.0 - a;
        let idx = (y as u32 * self.w + x as u32) as usize;
        let d = &mut self.px[idx];
        d[0] = (rgb[0] / 255.0) * a + d[0] * inv;
        d[1] = (rgb[1] / 255.0) * a + d[1] * inv;
        d[2] = (rgb[2] / 255.0) * a + d[2] * inv;
        d[3] = a + d[3] * inv;
    }

    /// Signed distance to a rounded box centered at `(cx, cy)` with half-size `(hx, hy)` and radius `r`.
    #[inline]
    fn sd_rrect(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
        let qx = (px - cx).abs() - (hx - r);
        let qy = (py - cy).abs() - (hy - r);
        let out = qx.max(0.0).hypot(qy.max(0.0));
        let inside = qx.max(qy).min(0.0);
        out + inside - r
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_rrect_grad(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        corners: [[f32; 3]; 4],
        alpha: f32,
    ) {
        if w <= 0.0 || h <= 0.0 || alpha <= 0.001 {
            return;
        }
        let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
        let (cx, cy, hx, hy) = (x + w * 0.5, y + h * 0.5, w * 0.5, h * 0.5);
        let x0 = (x.floor() as i32 - 1).max(0);
        let y0 = (y.floor() as i32 - 1).max(0);
        let x1 = ((x + w).ceil() as i32 + 1).min(self.w as i32);
        let y1 = ((y + h).ceil() as i32 + 1).min(self.h as i32);
        let [tl, tr, bl, br] = corners;
        for py in y0..y1 {
            let fy = py as f32 + 0.5;
            let v = ((fy - y) / h).clamp(0.0, 1.0);
            for px in x0..x1 {
                let fx = px as f32 + 0.5;
                let sd = Self::sd_rrect(fx, fy, cx, cy, hx, hy, r);
                let cov = (0.5 - sd).clamp(0.0, 1.0);
                if cov <= 0.0 {
                    continue;
                }
                let u = ((fx - x) / w).clamp(0.0, 1.0);
                let col = std::array::from_fn(|c| {
                    let top = tl[c] + (tr[c] - tl[c]) * u;
                    let bot = bl[c] + (br[c] - bl[c]) * u;
                    top + (bot - top) * v
                });
                self.put_f(px, py, col, alpha * cov);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_rrect(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: [u8; 3], alpha: f32) {
        let c = [f32::from(color[0]), f32::from(color[1]), f32::from(color[2])];
        self.fill_rrect_grad(x, y, w, h, radius, [c, c, c, c], alpha);
    }

    #[allow(clippy::too_many_arguments)]
    fn stroke_rrect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        thickness: f32,
        color: [u8; 3],
        alpha: f32,
    ) {
        if w <= 0.0 || h <= 0.0 || alpha <= 0.001 || thickness <= 0.0 {
            return;
        }
        let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
        let (cx, cy, hx, hy) = (x + w * 0.5, y + h * 0.5, w * 0.5, h * 0.5);
        let x0 = (x.floor() as i32 - 1).max(0);
        let y0 = (y.floor() as i32 - 1).max(0);
        let x1 = ((x + w).ceil() as i32 + 1).min(self.w as i32);
        let y1 = ((y + h).ceil() as i32 + 1).min(self.h as i32);
        let half_t = thickness * 0.5;
        for py in y0..y1 {
            let fy = py as f32 + 0.5;
            for px in x0..x1 {
                let fx = px as f32 + 0.5;
                let sd = Self::sd_rrect(fx, fy, cx, cy, hx, hy, r);
                let dist = (sd + half_t).abs() - half_t;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.put(px, py, color, alpha * cov);
                }
            }
        }
    }

    fn fill_circle(&mut self, cx: f32, cy: f32, radius: f32, color: [u8; 3], alpha: f32) {
        let x0 = ((cx - radius - 1.0).floor() as i32).max(0);
        let y0 = ((cy - radius - 1.0).floor() as i32).max(0);
        let x1 = ((cx + radius + 1.0).ceil() as i32).min(self.w as i32);
        let y1 = ((cy + radius + 1.0).ceil() as i32).min(self.h as i32);
        for py in y0..y1 {
            let fy = py as f32 + 0.5;
            for px in x0..x1 {
                let fx = px as f32 + 0.5;
                let d = (fx - cx).hypot(fy - cy) - radius;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.put(px, py, color, alpha * cov);
                }
            }
        }
    }

    fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [u8; 3], alpha: f32) {
        if w <= 0.0 || h <= 0.0 || alpha <= 0.001 {
            return;
        }
        let x0 = (x.floor() as i32).max(0);
        let y0 = (y.floor() as i32).max(0);
        let x1 = ((x + w).ceil() as i32).min(self.w as i32);
        let y1 = ((y + h).ceil() as i32).min(self.h as i32);
        for py in y0..y1 {
            let cy = ((py as f32 + 1.0).min(y + h) - (py as f32).max(y)).clamp(0.0, 1.0);
            for px in x0..x1 {
                let cx = ((px as f32 + 1.0).min(x + w) - (px as f32).max(x)).clamp(0.0, 1.0);
                self.put(px, py, color, alpha * cx * cy);
            }
        }
    }

    fn measure_text(&self, size: f32, weight: i32, face: Face, text: &str) -> (f32, f32) {
        if text.is_empty() {
            return (0.0, size);
        }
        GDI.with(|g| {
            let mut g = g.borrow_mut();
            let g = g.get_or_insert_with(Gdi::new);
            g.cached(face, size, weight, text)
                .map_or((0.0, size), |m| (m.0 as f32, m.1 as f32))
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn text(
        &mut self,
        x: f32,
        y: f32,
        size: f32,
        weight: i32,
        face: Face,
        color: [u8; 3],
        alpha: f32,
        align: Align,
        text: &str,
    ) -> f32 {
        if text.is_empty() || alpha <= 0.001 {
            return 0.0;
        }
        let Some(glyph) = GDI.with(|g| {
            let mut g = g.borrow_mut();
            let g = g.get_or_insert_with(Gdi::new);
            g.cached(face, size, weight, text)
        }) else {
            return 0.0;
        };
        let (gw, gh, mask) = (glyph.0, glyph.1, &glyph.2);
        let x0 = match align {
            Align::Left => x,
            Align::Center => x - gw as f32 * 0.5,
            Align::Right => x - gw as f32,
        }
        .round() as i32;
        let y0 = y.round() as i32;
        let s = self.shadow_strength * alpha;
        let off = (size / 15.0).round().max(1.0) as i32;
        let passes = [
            (off, off, [0, 0, 0], s),
            (0, off, [0, 0, 0], s * 0.6),
            (0, 0, color, alpha),
        ];
        for (dx, dy, col, a) in passes {
            if a <= 0.01 {
                continue;
            }
            for yy in 0..gh {
                let row = (yy * gw) as usize;
                for xx in 0..gw {
                    let m = mask[row + xx as usize];
                    if m > 0 {
                        self.put(x0 + xx as i32 + dx, y0 + yy as i32 + dy, col, a * (f32::from(m) / 255.0));
                    }
                }
            }
        }
        gw as f32
    }

    /// Exports straight RGBA8 for D3D12 alpha-blend plus an opaque RGB fallback.
    fn into_picture(self, fallback_bg: [u8; 3]) -> Picture {
        let len = (self.w * self.h) as usize;
        let mut rgba = Vec::with_capacity(len);
        let mut pixels = Vec::with_capacity(len);
        let fb = [
            f32::from(fallback_bg[0]) / 255.0,
            f32::from(fallback_bg[1]) / 255.0,
            f32::from(fallback_bg[2]) / 255.0,
        ];
        for [pr, pg, pb, a] in self.px {
            let a = a.clamp(0.0, 1.0);
            let (sr, sg, sb) = if a > 0.0005 {
                ((pr / a).clamp(0.0, 1.0), (pg / a).clamp(0.0, 1.0), (pb / a).clamp(0.0, 1.0))
            } else {
                (0.0, 0.0, 0.0)
            };
            rgba.push([
                (sr * 255.0).round() as u8,
                (sg * 255.0).round() as u8,
                (sb * 255.0).round() as u8,
                (a * 255.0).round() as u8,
            ]);

            let inv = 1.0 - a;
            pixels.push([
                ((pr + fb[0] * inv).clamp(0.0, 1.0) * 255.0).round() as u8,
                ((pg + fb[1] * inv).clamp(0.0, 1.0) * 255.0).round() as u8,
                ((pb + fb[2] * inv).clamp(0.0, 1.0) * 255.0).round() as u8,
            ]);
        }
        Picture { width: self.w, height: self.h, pixels, rgba: Some(rgba) }
    }
}

/// Thread-local supersampled GDI text rasterizer (`Segoe UI` / `Consolas`).
struct Gdi {
    dc: windows_sys::Win32::Graphics::Gdi::HDC,
    bmp: windows_sys::Win32::Graphics::Gdi::HBITMAP,
    bits: *mut u8,
    bw: u32,
    bh: u32,
    fonts: HashMap<(Face, i32, i32), windows_sys::Win32::Graphics::Gdi::HFONT>,
    cache: HashMap<(Face, u32, i32, String), Rc<(u32, u32, Vec<u8>)>>,
}

impl Gdi {
    fn new() -> Self {
        use std::ptr;
        use windows_sys::Win32::Graphics::Gdi::*;
        let (bw, bh) = (1536u32, 256u32);
        let mut bits: *mut core::ffi::c_void = ptr::null_mut();
        // SAFETY: plain GDI memory DC + top-down 32-bit DIB section owned by `Self`.
        let (dc, bmp) = unsafe {
            let dc = CreateCompatibleDC(ptr::null_mut());
            if dc.is_null() {
                return Self { dc, bmp: ptr::null_mut(), bits: ptr::null_mut(), bw, bh, fonts: HashMap::new(), cache: HashMap::new() };
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: bw as i32,
                    biHeight: -(bh as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..std::mem::zeroed()
                },
                bmiColors: [std::mem::zeroed()],
            };
            let bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            if !bmp.is_null() {
                SelectObject(dc, bmp);
                SetBkMode(dc, TRANSPARENT as i32);
                SetTextColor(dc, 0x00FF_FFFF);
            }
            (dc, bmp)
        };
        Self { dc, bmp, bits: bits.cast(), bw, bh, fonts: HashMap::new(), cache: HashMap::new() }
    }

    fn select_font(&mut self, face: Face, height_px: i32, weight: i32) {
        use windows_sys::Win32::Graphics::Gdi::*;
        let key = (face, height_px, weight);
        let font = *self.fonts.entry(key).or_insert_with(|| {
            let name: Vec<u16> = face.win_name().encode_utf16().chain([0]).collect();
            // SAFETY: NUL-terminated face name; created font owned and deleted in Drop.
            unsafe {
                CreateFontW(
                    -height_px.max(1),
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    u32::from(DEFAULT_CHARSET),
                    u32::from(OUT_DEFAULT_PRECIS),
                    u32::from(CLIP_DEFAULT_PRECIS),
                    u32::from(ANTIALIASED_QUALITY),
                    u32::from(DEFAULT_PITCH | FF_DONTCARE),
                    name.as_ptr(),
                )
            }
        });
        if !font.is_null() {
            // SAFETY: `self.dc` and `font` are live GDI handles owned by `self`.
            unsafe { SelectObject(self.dc, font) };
        }
    }

    fn cached(&mut self, face: Face, size: f32, weight: i32, text: &str) -> Option<Rc<(u32, u32, Vec<u8>)>> {
        let key = (face, (size * 4.0).round() as u32, weight, text.to_owned());
        if let Some(hit) = self.cache.get(&key) {
            return Some(hit.clone());
        }
        if self.cache.len() > 2048 {
            self.cache.clear();
        }
        let made = Rc::new(self.draw(face, size, weight, text)?);
        self.cache.insert(key, made.clone());
        Some(made)
    }

    fn draw(&mut self, face: Face, size: f32, weight: i32, text: &str) -> Option<(u32, u32, Vec<u8>)> {
        use windows_sys::Win32::Foundation::SIZE;
        use windows_sys::Win32::Graphics::Gdi::*;
        if self.dc.is_null() || self.bits.is_null() || text.is_empty() {
            return None;
        }
        let times = (self.bh / (size.round().max(1.0) as u32 * 2)).clamp(1, 3);
        let h_px = (size * times as f32).round().max(1.0) as i32;
        self.select_font(face, h_px, weight);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut sz = SIZE { cx: 0, cy: 0 };
        // SAFETY: `self.dc` has the selected font and DIB section (`bw x bh x 4`).
        unsafe {
            GetTextExtentPoint32W(self.dc, wide.as_ptr(), wide.len() as i32, &mut sz);
            let w = ((sz.cx.max(1) as u32).div_ceil(times) + 2).min(self.bw / times);
            let h = ((sz.cy.max(1) as u32).div_ceil(times) + 1).min(self.bh / times);
            let (lw, lh) = (w * times, h * times);
            for row in 0..lh {
                std::ptr::write_bytes(self.bits.add((row * self.bw * 4) as usize), 0, (lw * 4) as usize);
            }
            TextOutW(self.dc, 0, 0, wide.as_ptr(), wide.len() as i32);
            GdiFlush();
            let mut sum = vec![0u32; (w * h) as usize];
            for row in 0..lh {
                for col in 0..lw {
                    let p = self.bits.add(((row * self.bw + col) * 4) as usize);
                    let cov = (*p).max(*p.add(1)).max(*p.add(2));
                    sum[((row / times) * w + col / times) as usize] += u32::from(cov);
                }
            }
            let whole = (times * times * 255) as f32;
            let mask = sum
                .into_iter()
                .map(|v| ((v as f32 / whole).powf(0.84) * 255.0).round() as u8)
                .collect();
            Some((w, h, mask))
        }
    }
}

impl Drop for Gdi {
    fn drop(&mut self) {
        use windows_sys::Win32::Graphics::Gdi::*;
        // SAFETY: all handles were created and owned by `self`.
        unsafe {
            for (_, f) in self.fonts.drain() {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
            if !self.bmp.is_null() {
                DeleteObject(self.bmp);
            }
            if !self.dc.is_null() {
                DeleteDC(self.dc);
            }
        }
    }
}

thread_local! {
    static GDI: RefCell<Option<Gdi>> = const { RefCell::new(None) };
}

/// Formats an integer with ASCII thousands separators (`6916` -> `"6,916"`).
pub(crate) fn format_commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        let rem = s.len() - i;
        if i > 0 && rem % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Structured live pipeline compilation banner data (top-center overlay).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PipelineProgress {
    pub made: u64,
    pub of: u64,
    pub pressure: Option<String>,
}

/// Structured VRAM breakdown telemetry for Cask Reserve Full/Compact F9.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct VramData {
    pub used_gb: f64,
    pub target_gb: Option<f64>,
    pub budget_gb: f64,
    pub over_budget: bool,
    pub bar_parts: Vec<(u16, [u8; 3])>,
    pub budget_mark: u16,
    pub pools: Vec<(String, String, [u8; 3])>,
    pub shared: Option<(f64, f64, bool)>,
}

/// Structured live performance snapshot for Cask Reserve F9 (Compact & Full).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PerfData {
    pub compact: bool,
    pub fps: Option<f32>,
    pub fg_fps: Option<f32>,
    pub frame_ms: Option<f32>,
    pub render: Option<[u32; 4]>,
    pub bars: Vec<(u8, bool)>,
    pub low1_ms: Option<f32>,
    pub low01_ms: Option<f32>,
    pub longest_ms: Option<f32>,
    pub limiter: Option<(String, Option<String>, bool)>,
    pub gpu: Option<(f32, f32)>,
    pub cpu: Option<(f32, f32, Option<f32>)>,
    pub ram_gb: f64,
    pub vram: Option<VramData>,
    pub framewarp: Vec<(String, String, Tone)>,
    pub pipelines_total: u64,
    pub compiling: Option<(u64, u64)>,
}

fn draw_outer_card(c: &mut Canvas, t: &PanelTheme, op: f32, k: f32) {
    let w = c.w as f32;
    let h = c.h as f32;
    let r = 15.0 * k;
    c.fill_rrect_grad(0.0, 0.0, w, h, r, t.corners, op);
    let bdr_a = (op * 0.24).max(if op > 0.02 { 0.12 } else { 0.0 });
    if bdr_a > 0.0 {
        c.stroke_rrect(0.5, 0.5, w - 1.0, h - 1.0, r, (1.0 * k).max(1.0), t.border, bdr_a);
    }
}

fn draw_bento_box(c: &mut Canvas, t: &PanelTheme, op: f32, x: f32, y: f32, w: f32, h: f32, k: f32) {
    if op <= 0.02 {
        return;
    }
    let r = 10.0 * k;
    let fill_a = (op * 0.42).clamp(0.08, 0.62);
    c.fill_rrect(x, y, w, h, r, [0, 0, 0], fill_a);
    c.stroke_rrect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, r, (1.0 * k).max(1.0), t.border, (op * 0.11).max(0.05));
}

fn draw_progress_bar(c: &mut Canvas, t: &PanelTheme, x: f32, y: f32, w: f32, h: f32, frac: f32) {
    let r = h * 0.5;
    c.fill_rrect(x, y, w, h, r, [255, 255, 255], 0.12);
    let fw = (w * frac.clamp(0.0, 1.0)).max(if frac > 0.0 { h } else { 0.0 }).min(w);
    if fw > 0.5 {
        let c0 = [f32::from(t.accent[0]), f32::from(t.accent[1]), f32::from(t.accent[2])];
        let c1 = [f32::from(t.accent2[0]), f32::from(t.accent2[1]), f32::from(t.accent2[2])];
        c.fill_rrect_grad(x, y, fw, h, r, [c0, c1, c0, c1], 0.96);
    }
}

fn format_render_short([rw, rh, ow, oh]: [u32; 4]) -> String {
    if rw == ow && rh == oh {
        format!("{rw}x{rh} > {oh}p")
    } else {
        format!("{rw}x{rh} > {oh}p")
    }
}

fn format_fps_ms_compact(ms: f32) -> String {
    let fps = 1000.0 / ms.max(0.001);
    if ms < 99.95 {
        format!("{fps:.0} · {ms:.1}ms")
    } else {
        format!("{fps:.0} · {ms:.0}ms")
    }
}

fn fallback_rgb(t: &PanelTheme) -> [u8; 3] {
    [t.corners[2][0] as u8, t.corners[2][1] as u8, t.corners[2][2] as u8]
}

/// Logical unscaled size of the Compiling Pipelines banner (Cask Reserve, NO `W` badge).
pub(crate) fn pipeline_base_size(p: &PipelineProgress) -> (u32, u32) {
    let h = if p.pressure.is_some() { 76 } else { 58 };
    (348, h)
}

/// Renders the **Cask Reserve** Compiling Pipelines banner (without any `W` icon box).
pub(crate) fn render_pipeline_banner(p: &PipelineProgress, scale: f32) -> Picture {
    let k = scale.clamp(0.5, 4.0);
    let t = panels::theme();
    let op = panels::opacity();
    let (bw, bh) = pipeline_base_size(p);
    let (w, h) = ((bw as f32 * k).round() as u32, (bh as f32 * k).round() as u32);
    let mut c = Canvas::new(w, h, op);
    draw_outer_card(&mut c, t, op, k);

    let pad = 8.0 * k;
    let bx = pad;
    let by = pad;
    let bw_in = c.w as f32 - pad * 2.0;
    let bh_in = c.h as f32 - pad * 2.0;
    draw_bento_box(&mut c, t, op, bx, by, bw_in, bh_in, k);

    let ix = bx + 13.0 * k;
    let ir = bx + bw_in - 13.0 * k;
    let ty = by + 9.0 * k;

    c.text(ix, ty, 12.5 * k, 600, Face::Sans, FG_PRIMARY, 1.0, Align::Left, "Compiling pipelines");
    let count = format!("{} / {}", format_commas(p.made), format_commas(p.of));
    c.text(ir, ty, 12.5 * k, 600, Face::Mono, t.accent2, 1.0, Align::Right, &count);

    let bar_y = by + 29.0 * k;
    let frac = if p.of == 0 { 1.0 } else { (p.made as f32 / p.of as f32).clamp(0.0, 1.0) };
    draw_progress_bar(&mut c, t, ix, bar_y, ir - ix, (5.5 * k).max(3.0), frac);

    if let Some(msg) = &p.pressure {
        c.text(ix, by + 40.0 * k, 10.5 * k, 600, Face::Sans, FG_WARN, 0.96, Align::Left, msg);
    }

    c.into_picture(fallback_rgb(t))
}

/// Logical unscaled dimensions of the Cask Reserve F9 panel (Compact or Full).
pub(crate) fn perf_base_size(d: &PerfData) -> (u32, u32) {
    let w = 332u32;
    if d.compact {
        let has_tip = d.limiter.as_ref().is_some_and(|l| l.1.is_some());
        let h = if has_tip { 126 } else { 94 };
        return (w, h);
    }
    // Full Cask Reserve layout height
    let mut h = 20u32; // outer pad top + bottom
    // Block 1: Hero + Graph + 3 tiles (+ optional limiter strip)
    h += 130;
    if d.limiter.is_some() {
        h += 30;
    }
    // Gap + Block 2 (System 2x2 + optional Frame Warp rows)
    h += 8 + 46 + (d.framewarp.len() as u32 * 16);
    // Gap + Block 3 (VRAM pools + footer)
    h += 8;
    let pool_rows = d.vram.as_ref().map_or(0, |v| v.pools.len() as u32);
    let block3 = if d.vram.is_some() {
        44 + pool_rows * 15 + 28
    } else {
        32
    };
    h += block3;
    (w, h)
}

/// Renders either Compact or Full **Cask Reserve** Performance Panel (F9).
pub(crate) fn render_perf(d: &PerfData, scale: f32) -> Picture {
    if d.compact {
        render_perf_compact(d, scale)
    } else {
        render_perf_full(d, scale)
    }
}

fn render_perf_compact(d: &PerfData, scale: f32) -> Picture {
    let k = scale.clamp(0.5, 4.0);
    let t = panels::theme();
    let op = panels::opacity();
    let (bw, bh) = perf_base_size(d);
    let (w, h) = ((bw as f32 * k).round() as u32, (bh as f32 * k).round() as u32);
    let mut c = Canvas::new(w, h, op);
    draw_outer_card(&mut c, t, op, k);

    let pad = 10.0 * k;
    let gap = 8.0 * k;
    let inner_w = c.w as f32 - pad * 2.0;
    let top_h = 74.0 * k;
    let left_w = (inner_w - gap) * 0.43;
    let right_w = inner_w - gap - left_w;

    // Left Bento Card: Hero FPS + FG + ms
    draw_bento_box(&mut c, t, op, pad, pad, left_w, top_h, k);
    let lx = pad + 10.0 * k;
    c.text(lx, pad + 7.0 * k, 9.5 * k, 700, Face::Sans, FG_MUTED, 0.95, Align::Left, "FRAME RATE");
    let fps_str = d.fps.map_or_else(|| "-".into(), |f| format!("{f:.0}"));
    let fps_w = c.text(lx, pad + 20.0 * k, 25.0 * k, 700, Face::Mono, FG_PRIMARY, 1.0, Align::Left, &fps_str);
    if let Some(fg) = d.fg_fps {
        let fg_txt = format!("({fg:.0})");
        c.text(lx + fps_w + 5.0 * k, pad + 29.0 * k, 12.5 * k, 700, Face::Mono, FG_OK, 1.0, Align::Left, &fg_txt);
    }
    let ms_txt = d.frame_ms.map_or_else(|| "- ms".into(), |m| format!("{m:.1} ms"));
    c.text(lx, pad + 51.0 * k, 11.5 * k, 600, Face::Mono, t.accent2, 1.0, Align::Left, &ms_txt);

    // Right Bento Card: Render, 1% Low, Limiter/VRAM
    let rx = pad + left_w + gap;
    draw_bento_box(&mut c, t, op, rx, pad, right_w, top_h, k);
    let r_left = rx + 10.0 * k;
    let r_right = rx + right_w - 10.0 * k;
    let row_y = [pad + 10.0 * k, pad + 30.0 * k, pad + 50.0 * k];

    // Row 1: Render
    c.text(r_left, row_y[0], 11.0 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, "Render");
    let render_val = d.render.map_or_else(|| "Native".into(), format_render_short);
    c.text(r_right, row_y[0], 11.0 * k, 600, Face::Mono, t.accent2, 1.0, Align::Right, &render_val);

    // Row 2: 1% low
    c.text(r_left, row_y[1], 11.0 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, "1% low");
    let low_val = d.low1_ms.map_or_else(|| "-".into(), format_fps_ms_compact);
    c.text(r_right, row_y[1], 11.0 * k, 600, Face::Mono, t.accent2, 1.0, Align::Right, &low_val);

    // Row 3: Limiter (when active) or VRAM/GPU summary
    if let Some((short, _, is_danger)) = &d.limiter {
        let col = if *is_danger { FG_DANGER } else { FG_WARN };
        c.text(r_left, row_y[2], 11.0 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, "Limiter");
        c.text(r_right, row_y[2], 11.0 * k, 700, Face::Mono, col, 1.0, Align::Right, short);
    } else if let Some(v) = &d.vram {
        let col = if v.over_budget { FG_DANGER } else { t.accent2 };
        c.text(r_left, row_y[2], 11.0 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, "VRAM");
        let v_txt = format!("{:.1} / {:.1}G", v.used_gb, v.budget_gb);
        c.text(r_right, row_y[2], 11.0 * k, 600, Face::Mono, col, 1.0, Align::Right, &v_txt);
    } else if let Some((busy, _)) = d.gpu {
        c.text(r_left, row_y[2], 11.0 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, "GPU");
        c.text(r_right, row_y[2], 11.0 * k, 600, Face::Mono, t.accent2, 1.0, Align::Right, &format!("{busy:.0}%"));
    }

    // Optional Bottom Tip Pill when memory Limiter has an actionable tip
    if let Some((short, Some(tip), is_danger)) = &d.limiter {
        let ty = pad + top_h + gap;
        let th = 24.0 * k;
        let (fill_col, bdr_col, txt_col) = if *is_danger {
            ([248, 113, 113], [248, 113, 113], FG_DANGER_SOFT)
        } else {
            ([251, 191, 36], [251, 191, 36], [254, 240, 138])
        };
        if op > 0.02 {
            c.fill_rrect(pad, ty, inner_w, th, 8.0 * k, fill_col, 0.14);
            c.stroke_rrect(pad + 0.5, ty + 0.5, inner_w - 1.0, th - 1.0, 8.0 * k, (1.0 * k).max(1.0), bdr_col, 0.34);
        }
        let tip_line = format!("Tip: {tip}");
        c.text(pad + 10.0 * k, ty + 5.0 * k, 10.5 * k, 600, Face::Sans, txt_col, 1.0, Align::Left, &tip_line);
        let tag = if short.starts_with("VRAM") { "VRAM" } else if short.starts_with("RAM") { "RAM" } else { "MEM" };
        c.text(pad + inner_w - 10.0 * k, ty + 5.5 * k, 9.5 * k, 700, Face::Mono, txt_col, 0.85, Align::Right, tag);
    }

    c.into_picture(fallback_rgb(t))
}

fn render_perf_full(d: &PerfData, scale: f32) -> Picture {
    let k = scale.clamp(0.5, 4.0);
    let t = panels::theme();
    let op = panels::opacity();
    let (bw, bh) = perf_base_size(d);
    let (w, h) = ((bw as f32 * k).round() as u32, (bh as f32 * k).round() as u32);
    let mut c = Canvas::new(w, h, op);
    draw_outer_card(&mut c, t, op, k);

    let pad = 10.0 * k;
    let gap = 8.0 * k;
    let inner_w = c.w as f32 - pad * 2.0;
    let mut y = pad;

    // ===== BENTO BLOCK 1: Hero FPS, Frametime Bar Graph, 3 Lows Mini-Tiles =====
    let b1_h = (130.0 + if d.limiter.is_some() { 30.0 } else { 0.0 }) * k;
    draw_bento_box(&mut c, t, op, pad, y, inner_w, b1_h, k);
    let ix = pad + 11.0 * k;
    let ir = pad + inner_w - 11.0 * k;

    // Hero row
    let fps_str = d.fps.map_or_else(|| "-".into(), |f| format!("{f:.0}"));
    let fps_w = c.text(ix, y + 8.0 * k, 26.0 * k, 700, Face::Mono, FG_PRIMARY, 1.0, Align::Left, &fps_str);
    let mut cursor_x = ix + fps_w + 6.0 * k;
    if let Some(fg) = d.fg_fps {
        let pill_txt = format!("{fg:.0} FG");
        let (pw, _) = c.measure_text(11.0 * k, 700, Face::Mono, &pill_txt);
        let box_w = pw + 10.0 * k;
        let box_h = 18.0 * k;
        let py = y + 14.0 * k;
        c.fill_rrect(cursor_x, py, box_w, box_h, 6.0 * k, [56, 193, 114], 0.19);
        c.stroke_rrect(cursor_x + 0.5, py + 0.5, box_w - 1.0, box_h - 1.0, 6.0 * k, (1.0 * k).max(1.0), FG_OK, 0.32);
        c.text(cursor_x + box_w * 0.5, py + 2.5 * k, 11.0 * k, 700, Face::Mono, FG_OK, 1.0, Align::Center, &pill_txt);
        cursor_x += box_w + 5.0 * k;
    }
    c.text(cursor_x, y + 18.5 * k, 10.5 * k, 600, Face::Sans, FG_MUTED, 0.9, Align::Left, "fps");

    let ms_txt = d.frame_ms.map_or_else(|| "- ms".into(), |m| format!("{m:.1} ms"));
    c.text(ir, y + 9.0 * k, 12.5 * k, 700, Face::Mono, t.accent2, 1.0, Align::Right, &ms_txt);
    if let Some(ren) = d.render {
        let r_txt = format_render_short(ren);
        c.text(ir, y + 25.0 * k, 10.0 * k, 600, Face::Mono, FG_MUTED, 0.92, Align::Right, &r_txt);
    }

    // Frametime Bar Graph (rounded-top vertical gradient bars; hitches tinted coral)
    let gx = ix;
    let gy = y + 43.0 * k;
    let gw = ir - ix;
    let gh = 38.0 * k;
    c.fill_rect(gx, gy + gh - (1.0 * k).max(1.0), gw, (1.0 * k).max(1.0), [255, 255, 255], 0.12);
    if !d.bars.is_empty() {
        let n = d.bars.len().min(60);
        let slice = &d.bars[d.bars.len() - n..];
        let bar_gap = (1.2 * k).max(1.0);
        let slot_w = gw / 60.0;
        let bar_w = (slot_w - bar_gap).max(1.0);
        let start_x = gx + (60 - n) as f32 * slot_w;
        let c_top = [f32::from(t.accent2[0]), f32::from(t.accent2[1]), f32::from(t.accent2[2])];
        let c_bot = [f32::from(t.accent[0]) * 0.72, f32::from(t.accent[1]) * 0.72, f32::from(t.accent[2]) * 0.72];
        let h_top = [f32::from(FG_DANGER[0]), f32::from(FG_DANGER[1]), f32::from(FG_DANGER[2])];
        let h_bot = [f32::from(FG_DANGER[0]) * 0.65, f32::from(FG_DANGER[1]) * 0.65, f32::from(FG_DANGER[2]) * 0.65];
        for (i, &(tall, is_hitch)) in slice.iter().enumerate() {
            if tall == 0 {
                continue;
            }
            let bh = ((f32::from(tall) / 255.0) * (gh - 3.0 * k)).max(2.0 * k);
            let bx = start_x + i as f32 * slot_w;
            let by = gy + gh - (1.0 * k).max(1.0) - bh;
            let cols = if is_hitch { [h_top, h_top, h_bot, h_bot] } else { [c_top, c_top, c_bot, c_bot] };
            c.fill_rrect_grad(bx, by, bar_w, bh, (1.0 * k).min(bar_w * 0.4), cols, 0.94);
        }
    }

    // 3-Column Recessed Mini-Tiles: 1% Low / 0.1% Low / Longest
    let tile_y = y + 88.0 * k;
    let tile_h = 33.0 * k;
    let tile_gap = 6.0 * k;
    let tile_w = (gw - tile_gap * 2.0) / 3.0;
    let tiles = [
        ("1% LOW", d.low1_ms.map_or_else(|| "-".into(), format_fps_ms_compact), t.accent2),
        ("0.1% LOW", d.low01_ms.map_or_else(|| "-".into(), format_fps_ms_compact), t.accent2),
        ("LONGEST", d.longest_ms.map_or_else(|| "-".into(), |m| format!("{m:.0} ms")), FG_SOFT),
    ];
    for (idx, (lbl, val, col)) in tiles.into_iter().enumerate() {
        let tx = ix + idx as f32 * (tile_w + tile_gap);
        if op > 0.02 {
            c.fill_rrect(tx, tile_y, tile_w, tile_h, 7.0 * k, [255, 255, 255], 0.045);
        }
        let cx = tx + tile_w * 0.5;
        c.text(cx, tile_y + 4.0 * k, 8.8 * k, 700, Face::Sans, FG_MUTED, 0.92, Align::Center, lbl);
        c.text(cx, tile_y + 16.5 * k, 10.5 * k, 700, Face::Mono, col, 1.0, Align::Center, &val);
    }

    // Optional Limiter alert strip inside Block 1
    if let Some((short, tip, is_danger)) = &d.limiter {
        let ly = tile_y + tile_h + 6.0 * k;
        let lh = 22.0 * k;
        let (bg_c, fg_c) = if *is_danger { ([248, 113, 113], FG_DANGER_SOFT) } else { ([251, 191, 36], [254, 240, 138]) };
        if op > 0.02 {
            c.fill_rrect(ix, ly, gw, lh, 6.0 * k, bg_c, 0.15);
            c.stroke_rrect(ix + 0.5, ly + 0.5, gw - 1.0, lh - 1.0, 6.0 * k, (1.0 * k).max(1.0), bg_c, 0.34);
        }
        let msg = match tip {
            Some(tip) => format!("{short} · {tip}"),
            None => format!("Limiter: {short}"),
        };
        c.text(ix + 8.0 * k, ly + 4.5 * k, 10.0 * k, 600, Face::Sans, fg_c, 1.0, Align::Left, &msg);
    }

    y += b1_h + gap;

    // ===== BENTO BLOCK 2: System Strip (2x2 Grid + optional Reflex 2 rows) =====
    let b2_h = (46.0 + d.framewarp.len() as f32 * 16.0) * k;
    draw_bento_box(&mut c, t, op, pad, y, inner_w, b2_h, k);
    let col_gap = 12.0 * k;
    let col_w = (gw - col_gap) * 0.5;
    let c1_l = ix;
    let c1_r = ix + col_w;
    let c2_l = c1_r + col_gap;
    let c2_r = ir;
    let r1_y = y + 8.0 * k;
    let r2_y = y + 25.0 * k;

    // GPU
    c.text(c1_l, r1_y, 10.5 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, "GPU");
    let gpu_txt = d.gpu.map_or_else(|| "-".into(), |(b, cp)| format!("{b:.0}% · {cp:.0}M/f"));
    c.text(c1_r, r1_y, 10.5 * k, 600, Face::Mono, t.accent2, 1.0, Align::Right, &gpu_txt);

    // RAM
    c.text(c2_l, r1_y, 10.5 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, "RAM");
    c.text(c2_r, r1_y, 10.5 * k, 600, Face::Mono, t.accent2, 1.0, Align::Right, &format!("{:.1} GB", d.ram_gb));

    // CPU
    c.text(c1_l, r2_y, 10.5 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, "CPU");
    let (cpu_txt, cpu_col) = match d.cpu {
        Some((own, pc, _)) => (format!("{own:.0}% · PC {pc:.0}%"), if pc >= 90.0 { FG_WARN } else { t.accent2 }),
        None => ("-".into(), FG_MUTED),
    };
    c.text(c1_r, r2_y, 10.5 * k, 600, Face::Mono, cpu_col, 1.0, Align::Right, &cpu_txt);

    // Busiest Thread
    c.text(c2_l, r2_y, 10.5 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, "Thread");
    let (th_txt, th_col) = match d.cpu.and_then(|c| c.2) {
        Some(b) => (format!("{b:.0}% max"), if b >= 90.0 { FG_WARN } else { t.accent2 }),
        None => ("-".into(), FG_MUTED),
    };
    c.text(c2_r, r2_y, 10.5 * k, 600, Face::Mono, th_col, 1.0, Align::Right, &th_txt);

    // Optional Reflex 2 Frame Warp lines
    let mut fw_y = y + 44.0 * k;
    for (lbl, val, tone_v) in &d.framewarp {
        let col = match tone_v {
            Tone::Rgb(rgb) => *rgb,
            Tone::Fixed => FG_WARN,
            Tone::Dim => FG_MUTED,
            _ => t.accent2,
        };
        c.text(ix, fw_y, 10.5 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, lbl);
        c.text(ir, fw_y, 10.5 * k, 600, Face::Mono, col, 1.0, Align::Right, val);
        fw_y += 16.0 * k;
    }

    y += b2_h + gap;

    // ===== BENTO BLOCK 3: VRAM Pools & Pipelines =====
    let b3_h = (c.h as f32 - pad - y).max(28.0 * k);
    draw_bento_box(&mut c, t, op, pad, y, inner_w, b3_h, k);
    let mut py = y + 9.0 * k;

    if let Some(v) = &d.vram {
        let hdr_left = match v.target_gb {
            Some(tgt) => format!("VRAM {:.1} / {:.1} GB", v.used_gb, tgt),
            None => format!("VRAM {:.1} GB", v.used_gb),
        };
        let hdr_col = if v.over_budget { FG_DANGER } else { t.accent2 };
        c.text(ix, py, 10.5 * k, 700, Face::Mono, hdr_col, 1.0, Align::Left, &hdr_left);
        c.text(ir, py, 10.5 * k, 600, Face::Mono, FG_MUTED, 0.95, Align::Right, &format!("DXGI {:.1} GB", v.budget_gb));
        py += 18.0 * k;

        // Rounded Segmented VRAM Bar + crisp white vertical budget marker
        let bar_h = (6.0 * k).max(4.0);
        let bar_r = bar_h * 0.5;
        c.fill_rrect(ix, py, gw, bar_h, bar_r, [255, 255, 255], 0.10);
        let mut cursor = 0u64;
        let seg_gap = (1.0 * k).max(1.0);
        for &(len, col) in &v.bar_parts {
            if len == 0 {
                continue;
            }
            let next = (cursor + u64::from(len)).min(u64::from(u16::MAX));
            let x0 = ix + (cursor as f32 / f32::from(u16::MAX)) * gw;
            let x1 = ix + (next as f32 / f32::from(u16::MAX)) * gw;
            let sw = (x1 - x0 - seg_gap * 0.5).max(1.0);
            if x0 + sw <= ix + gw + 0.5 {
                c.fill_rrect(x0, py, sw.min(ix + gw - x0), bar_h, (bar_r).min(sw * 0.5), col, 0.95);
            }
            cursor = next;
        }
        let mx = ix + (f32::from(v.budget_mark) / f32::from(u16::MAX)) * gw;
        let mw = (2.0 * k).max(1.5);
        c.fill_rrect((mx - mw * 0.5).clamp(ix, ir - mw), py - 2.0 * k, mw, bar_h + 4.0 * k, 1.0 * k, [255, 255, 255], 0.96);
        py += 14.0 * k;

        // VRAM Pool Rows with smooth anti-aliased colored dots
        let dot_r = (3.0 * k).max(2.0);
        for (name, sz, col) in &v.pools {
            c.fill_circle(ix + dot_r, py + 6.5 * k, dot_r, *col, 0.96);
            c.text(ix + dot_r * 2.0 + 6.0 * k, py, 10.5 * k, 400, Face::Sans, FG_SOFT, 0.96, Align::Left, name);
            c.text(ir, py, 10.5 * k, 600, Face::Mono, FG_PRIMARY, 1.0, Align::Right, sz);
            py += 15.0 * k;
        }

        // Hairline divider before footer
        py += 3.0 * k;
        c.fill_rect(ix, py, gw, (1.0 * k).max(1.0), [255, 255, 255], 0.10);
        py += 6.0 * k;
    }

    // Footer: Shared VRAM & Pipelines count
    if let Some((used, budget, over)) = d.vram.as_ref().and_then(|v| v.shared) {
        let lbl_w = c.text(ix, py, 10.5 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Left, "Shared ");
        let col = if over { FG_DANGER } else { t.accent2 };
        c.text(ix + lbl_w, py, 10.5 * k, 600, Face::Mono, col, 1.0, Align::Left, &format!("{used:.1}/{budget:.1} GB"));
    }
    let pipe_str = match d.compiling {
        Some((making, queued)) => format!("{} (+{})", format_commas(d.pipelines_total), making + queued),
        None => format_commas(d.pipelines_total),
    };
    let val_w = c.text(ir, py, 10.5 * k, 700, Face::Mono, t.accent2, 1.0, Align::Right, &pipe_str);
    c.text(ir - val_w - 4.0 * k, py, 10.5 * k, 600, Face::Sans, FG_MUTED, 0.95, Align::Right, "Pipelines");

    c.into_picture(fallback_rgb(t))
}

/// Gives grid-based panels (F10 Settings Menu & Advisor Alerts) the same
/// Whiskey rounded-corner gradient glass framing and opacity alpha-blending
/// without altering grid coordinates used by mouse slider hit-testing.
pub(crate) fn apply_whiskey_glass(picture: &mut Picture, base_bg: [u8; 3], scale: f32) {
    let t = panels::theme();
    let op = panels::opacity().clamp(0.18, 1.0); // keep F10 menu legible even at 0% HUD opacity
    let (w, h) = (picture.width, picture.height);
    if w == 0 || h == 0 {
        return;
    }
    let radius = (12.0 * scale).clamp(4.0, w.min(h) as f32 * 0.45);
    let (cx, cy, hx, hy) = (w as f32 * 0.5, h as f32 * 0.5, w as f32 * 0.5, h as f32 * 0.5);
    let [tl, tr, bl, br] = t.corners;
    let mut rgba = Vec::with_capacity((w * h) as usize);
    for py in 0..h {
        let fy = py as f32 + 0.5;
        let v = fy / h as f32;
        for px in 0..w {
            let fx = px as f32 + 0.5;
            let u = fx / w as f32;
            let sd = Canvas::sd_rrect(fx, fy, cx, cy, hx, hy, radius);
            let cov = (0.5 - sd).clamp(0.0, 1.0);
            let src = picture.pixels[(py * w + px) as usize];
            if cov <= 0.001 {
                rgba.push([0, 0, 0, 0]);
                continue;
            }
            let is_bg = src == base_bg;
            let border_dist = (sd + 0.75).abs() - 0.75;
            let border_cov = (0.5 - border_dist).clamp(0.0, 1.0);
            if border_cov > 0.15 {
                rgba.push([
                    t.border[0],
                    t.border[1],
                    t.border[2],
                    ((op * 0.35 + 0.25).min(1.0) * border_cov * cov * 255.0).round() as u8,
                ]);
            } else if is_bg {
                let col: [u8; 3] = std::array::from_fn(|i| {
                    let top = tl[i] + (tr[i] - tl[i]) * u;
                    let bot = bl[i] + (br[i] - bl[i]) * u;
                    (top + (bot - top) * v).round().clamp(0.0, 255.0) as u8
                });
                rgba.push([col[0], col[1], col[2], (op * cov * 255.0).round() as u8]);
            } else {
                // Foreground text, bars, selected row, or accents stay crisp and solid.
                rgba.push([src[0], src[1], src[2], (cov * 255.0).round() as u8]);
            }
        }
    }
    picture.rgba = Some(rgba);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_thousands_with_commas() {
        assert_eq!(format_commas(0), "0");
        assert_eq!(format_commas(999), "999");
        assert_eq!(format_commas(6916), "6,916");
        assert_eq!(format_commas(22868), "22,868");
        assert_eq!(format_commas(1_234_567), "1,234,567");
    }

    #[test]
    fn cask_renders_compact_full_and_pipeline_banner_with_alpha() {
        let pipe = render_pipeline_banner(
            &PipelineProgress { made: 6916, of: 22868, pressure: None },
            1.0,
        );
        assert!(pipe.width > 200 && pipe.height > 40);
        let rgba = pipe.rgba.as_ref().expect("rgba present");
        assert_eq!(rgba.len(), (pipe.width * pipe.height) as usize);
        // Rounded outer corners must be fully transparent (alpha = 0).
        assert_eq!(rgba[0][3], 0);
        // Center pixels must have non-zero alpha.
        let mid = ((pipe.height / 2) * pipe.width + pipe.width / 2) as usize;
        assert!(rgba[mid][3] > 0);

        let perf = PerfData {
            compact: false,
            fps: Some(12.0),
            fg_fps: Some(25.0),
            frame_ms: Some(80.2),
            render: Some([960, 544, 1920, 1080]),
            bars: vec![(140, false), (220, true), (110, false)],
            low1_ms: Some(203.0),
            low01_ms: Some(219.0),
            longest_ms: Some(219.0),
            limiter: Some(("VRAM 5.2/3.3 GB".into(), Some("lower Texture detail or DLSS".into()), true)),
            gpu: Some((100.0, 1.0)),
            cpu: Some((9.0, 11.0, Some(12.0))),
            ram_gb: 4.2,
            vram: Some(VramData {
                used_gb: 5.2,
                target_gb: Some(3.1),
                budget_gb: 3.3,
                over_budget: true,
                bar_parts: vec![(15000, [103, 232, 249]), (12000, [192, 132, 252])],
                budget_mark: 32000,
                pools: vec![
                    ("title memory copies".into(), "851 MB".into(), [103, 232, 249]),
                    ("geometry pieces".into(), "820 MB".into(), [192, 132, 252]),
                ],
                shared: Some((1.5, 7.1, false)),
            }),
            framewarp: Vec::new(),
            pipelines_total: 16013,
            compiling: None,
        };
        let full_pic = render_perf(&perf, 1.0);
        assert!(full_pic.rgba.is_some());
        assert_eq!(full_pic.rgba.as_ref().unwrap()[0][3], 0);

        let compact_pic = render_perf(&PerfData { compact: true, ..perf }, 1.0);
        assert!(compact_pic.height < full_pic.height);
        assert!(compact_pic.rgba.is_some());
    }
}
