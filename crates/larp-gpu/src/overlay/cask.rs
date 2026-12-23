//! **SF90 Modena Deck** in-game HUD renderer for Whiskey:
//! anti-aliased SDF surfaces with Modena Gold / theme accent top edge,
//! slanted `-12°` motorsport speed-bar frametime trace, crisp supersampled
//! Windows GDI typography (zero dot-matrix), Shown + Real FPS readouts,
//! compact 3-column hardware bars, and a matching pipeline compilation banner.
//!
//! Draws on the CPU (worker thread at 4 Hz for F9; on change for banners) into
//! float32 premultiplied RGBA and emits straight RGBA8 for D3D12 alpha blending
//! plus an opaque RGB fallback.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::panels::{self, PanelTheme};
use super::{Picture, Tone};

const FG_PRIMARY: [u8; 3] = [248, 246, 242];
const FG_SOFT: [u8; 3] = [212, 212, 218];
const FG_MUTED: [u8; 3] = [148, 148, 158];
const FG_DARK_INK: [u8; 3] = [14, 14, 16];
#[allow(dead_code)]
const FG_OK: [u8; 3] = [74, 222, 128];
const FG_WARN: [u8; 3] = [251, 191, 36];
const FG_DANGER: [u8; 3] = [251, 113, 133];
const FG_DANGER_SOFT: [u8; 3] = [254, 202, 202];

/// Typography family rendered via supersampled Windows GDI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Face {
    #[allow(dead_code)]
    Sans,
    Mono,
}

impl Face {
    fn win_name(self) -> &'static str {
        match self {
            Face::Sans | Face::Mono => "Bahnschrift",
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

    /// Anti-aliased parallelogram slanted right by `skew_dx` from bottom to top
    /// (positive `skew_dx` matches CSS `skewX(-deg)`).
    #[allow(clippy::too_many_arguments)]
    fn fill_skew_rect(&mut self, x: f32, y: f32, w: f32, h: f32, skew_dx: f32, color: [u8; 3], alpha: f32) {
        if w <= 0.0 || h <= 0.0 || alpha <= 0.001 {
            return;
        }
        let y0 = (y.floor() as i32).max(0);
        let y1 = ((y + h).ceil() as i32).min(self.h as i32);
        let half_s = skew_dx * 0.5;
        for py in y0..y1 {
            let fy = py as f32 + 0.5;
            let cy = ((py as f32 + 1.0).min(y + h) - (py as f32).max(y)).clamp(0.0, 1.0);
            let t = ((fy - y) / h).clamp(0.0, 1.0);
            // Top (t=0) shifts right by +half_s; bottom (t=1) shifts left by -half_s.
            let shift = half_s * (1.0 - 2.0 * t);
            let lx = x + shift;
            let rx = lx + w;
            let x0 = (lx.floor() as i32).max(0);
            let x1 = (rx.ceil() as i32).min(self.w as i32);
            for px in x0..x1 {
                let cx = ((px as f32 + 1.0).min(rx) - (px as f32).max(lx)).clamp(0.0, 1.0);
                self.put(px, py, color, alpha * cx * cy);
            }
        }
    }

    /// 3x3 supersampled anti-aliased polygon fill (even-odd rule) for crisp vector emblems.
    fn fill_poly(&mut self, pts: &[(f32, f32)], color: [u8; 3], alpha: f32) {
        if pts.len() < 3 || alpha <= 0.001 {
            return;
        }
        let (mut min_x, mut min_y) = (f32::INFINITY, f32::INFINITY);
        let (mut max_x, mut max_y) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for &(px, py) in pts {
            min_x = min_x.min(px);
            min_y = min_y.min(py);
            max_x = max_x.max(px);
            max_y = max_y.max(py);
        }
        let x0 = (min_x.floor() as i32 - 1).max(0);
        let y0 = (min_y.floor() as i32 - 1).max(0);
        let x1 = (max_x.ceil() as i32 + 1).min(self.w as i32);
        let y1 = (max_y.ceil() as i32 + 1).min(self.h as i32);
        const OFF: [f32; 3] = [1.0 / 6.0, 0.5, 5.0 / 6.0];
        let n = pts.len();
        for py in y0..y1 {
            for px in x0..x1 {
                let mut hits = 0u32;
                for &oy in &OFF {
                    let sy = py as f32 + oy;
                    for &ox in &OFF {
                        let sx = px as f32 + ox;
                        let mut inside = false;
                        let mut j = n - 1;
                        for i in 0..n {
                            let (xi, yi) = pts[i];
                            let (xj, yj) = pts[j];
                            if ((yi > sy) != (yj > sy))
                                && (sx < (xj - xi) * (sy - yi) / (yj - yi) + xi)
                            {
                                inside = !inside;
                            }
                            j = i;
                        }
                        if inside {
                            hits += 1;
                        }
                    }
                }
                if hits > 0 {
                    self.put(px, py, color, alpha * (hits as f32 / 9.0));
                }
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

/// Procedural 5x7 LED dot-matrix bitmasks (MSB = left column bit 4, LSB = right column bit 0).
fn dot_glyph(ch: char) -> [u8; 7] {
    match ch {
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        'F' | 'f' => [0b11111, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000, 0b10000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        'x' | 'X' => [0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b00000],
        _ => [0b00000, 0b00000, 0b00000, 0b00100, 0b00000, 0b00000, 0b00000],
    }
}

fn dot_matrix_size(text: &str, dot_r: f32, pitch: f32) -> (f32, f32) {
    let count = text.chars().count().max(1) as f32;
    let total_cols = count * 5.0 + (count - 1.0) * 1.6;
    ((total_cols - 1.0).max(0.0) * pitch + dot_r * 2.0, 6.0 * pitch + dot_r * 2.0)
}

#[allow(clippy::too_many_arguments)]
fn draw_dot_matrix(
    c: &mut Canvas,
    x: f32,
    y: f32,
    text: &str,
    dot_r: f32,
    pitch: f32,
    lit: [u8; 3],
    dim_alpha: f32,
) -> f32 {
    let mut chars = 0usize;
    for (ci, ch) in text.chars().enumerate() {
        chars += 1;
        let glyph = dot_glyph(ch);
        let x_off = ci as f32 * 6.6 * pitch;
        for (row, &bits) in glyph.iter().enumerate() {
            let cy = y + dot_r + row as f32 * pitch;
            for col in 0..5 {
                let on = ((bits >> (4 - col)) & 1) != 0;
                let cx = x + dot_r + x_off + col as f32 * pitch;
                if on {
                    c.fill_circle(cx, cy, dot_r, lit, 0.99);
                } else if dim_alpha > 0.005 {
                    c.fill_circle(cx, cy, (dot_r * 0.72).max(0.65), [255, 255, 255], dim_alpha);
                }
            }
        }
    }
    if chars == 0 {
        0.0
    } else {
        dot_matrix_size(text, dot_r, pitch).0
    }
}

/// Blends SF90 carbon `#0C0C0E` with a subtle 22% tint from the
/// active Whiskey `PanelTheme` so all 11 themes stay cohesive.
fn sf90_shell_corners(t: &PanelTheme) -> [[f32; 3]; 4] {
    let base: [[f32; 3]; 4] = [
        [14.0, 14.0, 16.0],
        [18.0, 18.0, 21.0],
        [10.0, 10.0, 12.0],
        [13.0, 13.0, 16.0],
    ];
    std::array::from_fn(|i| {
        std::array::from_fn(|ch| base[i][ch] * 0.78 + t.corners[i][ch] * 0.22)
    })
}

fn draw_sf90_shell(c: &mut Canvas, t: &PanelTheme, op: f32, radius: f32, k: f32) {
    let w = c.w as f32;
    let h = c.h as f32;
    let r = radius.min(w * 0.5).min(h * 0.5);
    let shell_op = (op * 1.12).clamp(0.0, 0.96);
    c.fill_rrect_grad(0.0, 0.0, w, h, r, sf90_shell_corners(t), shell_op);

    // Crisp 2.5px SF90 top accent edge.
    if shell_op > 0.05 {
        let bar_h = (2.6 * k).max(2.0);
        let inset = (r * 0.45).max(2.0);
        c.fill_rect(inset, 0.0, (w - inset * 2.0).max(1.0), bar_h, t.accent, (shell_op * 1.05).min(0.98));
    }

    let bdr_a = (shell_op * 0.28).max(if op > 0.02 { 0.16 } else { 0.0 });
    if bdr_a > 0.0 {
        c.stroke_rrect(0.5, 0.5, w - 1.0, h - 1.0, r, (1.0 * k).max(1.0), t.border, bdr_a);
    }
}

fn draw_sf90_well(c: &mut Canvas, op: f32, x: f32, y: f32, w: f32, h: f32, r: f32, k: f32) {
    if op <= 0.02 {
        return;
    }
    let fill_a = (op * 0.52).clamp(0.14, 0.62);
    c.fill_rrect(x, y, w, h, r, [0, 0, 0], fill_a);
    c.stroke_rrect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, r, (1.0 * k).max(1.0), [255, 255, 255], (op * 0.09).max(0.05));
}

fn draw_sf90_rule(c: &mut Canvas, x0: f32, x1: f32, y: f32, k: f32) {
    c.fill_rect(x0, y, (x1 - x0).max(0.0), (1.0 * k).max(1.0), [255, 255, 255], 0.10);
}

/// Bold angular GT Twin-Blade `W` vector emblem (viewBox `28x20`).
fn draw_gt_twin_blade_w(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, color: [u8; 3], alpha: f32) {
    const POLY: [(f32, f32); 13] = [
        (1.5, 2.0),
        (6.5, 2.0),
        (10.2, 13.5),
        (13.5, 3.5),
        (16.5, 3.5),
        (19.8, 13.5),
        (23.5, 2.0),
        (27.0, 2.0),
        (21.5, 18.5),
        (17.3, 18.5),
        (14.9, 10.6),
        (12.5, 18.5),
        (8.3, 18.5),
    ];
    let sx = w / 28.0;
    let sy = h / 20.0;
    let pts: [(f32, f32); 13] = std::array::from_fn(|i| (x + POLY[i].0 * sx, y + POLY[i].1 * sy));
    c.fill_poly(&pts, color, alpha);
}

/// **Frame Trace B — SF90 Skewed Speed-Bars (`-12°`)** with dashed mid-line.
#[allow(clippy::too_many_arguments)]
fn draw_sf90_skew_trace(
    c: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    bars: &[(u8, bool)],
    cols: usize,
    accent: [u8; 3],
    accent2: [u8; 3],
    k: f32,
) {
    if cols < 2 || w <= 6.0 || h <= 6.0 {
        return;
    }
    // Subtle dashed horizontal reference line at mid-height.
    let mid_y = y + h * 0.5;
    let dash = (4.0 * k).max(3.0);
    let mut dx = x;
    while dx < x + w - 1.0 {
        c.fill_rect(dx, mid_y, dash.min(x + w - dx), (1.0 * k).max(1.0), accent, 0.24);
        dx += dash * 1.85;
    }

    let pad_x = (4.0 * k).max(3.0);
    let usable_w = (w - pad_x * 2.0).max(4.0);
    let slot = usable_w / cols as f32;
    let bar_w = (slot - (2.2 * k).max(1.4)).max(1.8);
    let start = bars.len().saturating_sub(cols);
    let active_len = bars.len() - start;
    let pad_left = cols - active_len;

    for i in 0..cols {
        let (tall, is_hitch) = if i < pad_left || bars.is_empty() {
            (0u8, false)
        } else {
            bars[start + (i - pad_left)]
        };
        if tall == 0 {
            continue;
        }
        let frac = (f32::from(tall) / 255.0).clamp(0.10, 1.0);
        let bh = (frac * (h - 2.0 * k)).max(2.0 * k);
        let bx = x + pad_x + i as f32 * slot;
        let by = y + h - bh;
        // ~12° right-leaning parallelogram (tan(12°) ≈ 0.212).
        let skew = bh * 0.212;
        let (col, alpha) = if is_hitch || tall >= 220 {
            (FG_DANGER, 0.98)
        } else if tall >= 165 {
            (accent2, 0.95)
        } else {
            (accent, 0.52)
        };
        c.fill_skew_rect(bx, by, bar_w, bh, skew, col, alpha);
    }
}

/// Crisp flat SF90 hardware progress bar with optional white WDDM budget notch.
#[allow(clippy::too_many_arguments)]
fn draw_sf90_bar(
    c: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    pct: f32,
    accent: [u8; 3],
    hot_end: bool,
    mark_frac: Option<f32>,
    k: f32,
) {
    if w <= 4.0 || h <= 1.0 {
        return;
    }
    let frac = pct.clamp(0.0, 100.0) / 100.0;
    c.fill_rect(x, y, w, h, [255, 255, 255], 0.09);
    let fill_w = (w * frac).min(w);
    if fill_w > 0.5 {
        let col = if hot_end && pct >= 93.0 { FG_DANGER } else { accent };
        c.fill_rect(x, y, fill_w, h, col, 0.96);
    }
    if let Some(mf) = mark_frac {
        let mx = x + mf.clamp(0.0, 1.0) * w;
        let mw = (1.8 * k).max(1.2);
        c.fill_rect((mx - mw * 0.5).clamp(x, x + w - mw), y - 1.5 * k, mw, h + 3.0 * k, [255, 255, 255], 0.94);
    }
}

fn format_render_short([rw, rh, _ow, oh]: [u32; 4]) -> String {
    format!("{rw}x{rh} > {oh}p")
}

fn format_fps_only(ms: f32) -> String {
    format!("{:.0}", 1000.0 / ms.max(0.001))
}

fn short_pool_name(name: &str) -> &str {
    match name {
        "named by no pool" => "Core/Misc",
        "streamed textures" => "Streamed",
        "texture objects" => "Textures",
        "geometry pieces" => "Geometry",
        "alias pool, shared" => "Alias Pool",
        "title memory copies" => "Copies",
        "fed graphics heap" => "GFX Heap",
        "heaps' free space" => "Heap Slack",
        "ray tracing" => "RayTrace",
        "bind scratch, tables" => "Bind Scratch",
        "the smaller ones" => "Other",
        other => other,
    }
}

fn fallback_rgb(t: &PanelTheme) -> [u8; 3] {
    let corners = sf90_shell_corners(t);
    [corners[2][0] as u8, corners[2][1] as u8, corners[2][2] as u8]
}

/// Logical unscaled size of the SF90 Modena Compiling Pipelines banner.
pub(crate) fn pipeline_base_size(p: &PipelineProgress) -> (u32, u32) {
    let h = if p.pressure.is_some() { 64 } else { 48 };
    (364, h)
}

/// Renders the **SF90 Modena** Compiling Pipelines banner.
pub(crate) fn render_pipeline_banner(p: &PipelineProgress, scale: f32) -> Picture {
    let k = scale.clamp(0.5, 4.0);
    let t = panels::theme();
    let op = panels::opacity();
    let (bw, bh) = pipeline_base_size(p);
    let (w, h) = ((bw as f32 * k).round() as u32, (bh as f32 * k).round() as u32);
    let mut c = Canvas::new(w, h, op);
    draw_sf90_shell(&mut c, t, op, 6.0 * k, k);

    let ix = 14.0 * k;
    let ir = c.w as f32 - 14.0 * k;
    let ty = 11.0 * k;

    let ww = 18.0 * k;
    draw_gt_twin_blade_w(&mut c, ix, ty + 0.5 * k, ww, 13.0 * k, t.accent, 1.0);
    c.text(ix + ww + 7.0 * k, ty, 10.5 * k, 700, Face::Mono, FG_PRIMARY, 1.0, Align::Left, "COMPILING PIPELINES");
    let count = format!("{} / {}", format_commas(p.made), format_commas(p.of));
    c.text(ir, ty, 10.5 * k, 700, Face::Mono, t.accent2, 1.0, Align::Right, &count);

    let frac = if p.of == 0 { 1.0 } else { (p.made as f32 / p.of as f32).clamp(0.0, 1.0) };
    draw_sf90_bar(&mut c, ix, 31.0 * k, ir - ix, 5.0 * k, frac * 100.0, t.accent, false, None, k);

    if let Some(msg) = &p.pressure {
        c.text(ix, 43.0 * k, 9.8 * k, 600, Face::Mono, FG_WARN, 0.96, Align::Left, msg);
    }

    c.into_picture(fallback_rgb(t))
}

/// Logical unscaled dimensions of the **SF90 Modena** F9 HUD (Compact or Full).
pub(crate) fn perf_base_size(d: &PerfData) -> (u32, u32) {
    if d.compact {
        let has_tip = d.limiter.as_ref().is_some_and(|l| l.1.is_some());
        let h = if has_tip { 82 } else { 58 };
        return (392, h);
    }
    let w = 420u32;
    let mut h = 22u32; // outer top + bottom padding
    h += 22; // Header: GT Twin-Blade W + WHISKEY pill // v0.7.9 + slanted FG badge
    h += 8 + 64; // 3 slanted SF90 hero cells (FPS+REAL | FRAMETIME | VRAM)
    h += 8 + 78; // Frame Trace B (Skewed Speed-Bars) + 1% / 0.1% / FG MULT
    if d.limiter.as_ref().is_some_and(|l| l.1.is_some()) {
        h += 24;
    }
    h += 8 + 30 + (d.framewarp.len() as u32 * 16); // Compact 3-col GPU/CPU/VRAM horizontal bars
    let pool_rows = d.vram.as_ref().map_or(0, |v| v.pools.len().min(6).div_ceil(2) as u32);
    h += 8 + pool_rows * 15 + 22; // 2-col VRAM breakdown + RAM/DXGI/PSO footer
    (w, h)
}

/// Renders either Compact or Full **SF90 Modena** Performance HUD (F9).
pub(crate) fn render_perf(d: &PerfData, scale: f32) -> Picture {
    if d.compact {
        render_perf_compact(d, scale)
    } else {
        render_perf_full(d, scale)
    }
}

fn whiskey_version() -> &'static str {
    static VER: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    VER.get_or_init(|| {
        let raw = std::env::var("LARP_WHISKEY_VERSION")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| option_env!("WHISKEY_VERSION").unwrap_or("0.7.9").to_owned());
        let trimmed = raw.trim_start_matches(['v', 'V']);
        format!("v{trimmed}")
    })
    .as_str()
}

fn fg_badge_label(d: &PerfData) -> String {
    match (d.fps, d.fg_fps) {
        (Some(base), Some(fg)) if base > 1.0 && fg > base * 1.25 => {
            let mult = (fg / base).round().clamp(2.0, 6.0) as u32;
            format!("FG {mult}X")
        }
        (_, Some(_)) => "FG ON".to_owned(),
        _ => "NATIVE".to_owned(),
    }
}

fn render_perf_compact(d: &PerfData, scale: f32) -> Picture {
    let k = scale.clamp(0.5, 4.0);
    let t = panels::theme();
    let op = panels::opacity();
    let (bw, bh) = perf_base_size(d);
    let (w, h) = ((bw as f32 * k).round() as u32, (bh as f32 * k).round() as u32);
    let mut c = Canvas::new(w, h, op);
    draw_sf90_shell(&mut c, t, op, 6.0 * k, k);

    let pad = 13.0 * k;
    let ir = c.w as f32 - pad;
    let top_y = 11.0 * k;
    let mut x = pad;

    // GT Twin-Blade "W" emblem
    let w_w = 19.0 * k;
    draw_gt_twin_blade_w(&mut c, x, top_y + 2.5 * k, w_w, 13.5 * k, t.accent, 1.0);
    x += w_w + 7.5 * k;

    // Crisp Shown FPS + optional "(REAL)" in parentheses when FG is active
    let hero_fps = d.fg_fps.or(d.fps);
    let fps_str = hero_fps.map_or_else(|| "--".into(), |f| format!("{:.0}", f.clamp(0.0, 999.0)));
    let fw = c.text(x, top_y - 2.0 * k, 18.5 * k, 700, Face::Sans, FG_PRIMARY, 1.0, Align::Left, &fps_str);
    x += fw + 4.0 * k;

    if let (Some(base), Some(_)) = (d.fps, d.fg_fps) {
        let real_s = format!("({base:.0})");
        let rw = c.text(x, top_y + 4.0 * k, 10.0 * k, 600, Face::Mono, t.accent2, 0.95, Align::Left, &real_s);
        x += rw + 7.0 * k;
    } else {
        x += 4.0 * k;
    }

    // Slanted SF90 FG badge
    let badge = fg_badge_label(d);
    let is_fg = d.fg_fps.is_some();
    let (bw_txt, _) = c.measure_text(9.0 * k, 700, Face::Mono, &badge);
    let pill_w = bw_txt + 12.0 * k;
    let pill_h = 16.0 * k;
    if is_fg {
        c.fill_skew_rect(x, top_y + 2.0 * k, pill_w, pill_h, 3.6 * k, t.accent, 0.96);
        c.text(x + pill_w * 0.5, top_y + 4.0 * k, 9.0 * k, 700, Face::Mono, FG_DARK_INK, 1.0, Align::Center, &badge);
    } else {
        c.fill_skew_rect(x, top_y + 2.0 * k, pill_w, pill_h, 3.6 * k, [255, 255, 255], 0.12);
        c.text(x + pill_w * 0.5, top_y + 4.0 * k, 9.0 * k, 700, Face::Mono, FG_PRIMARY, 0.95, Align::Center, &badge);
    }
    x += pill_w + 8.0 * k;

    // Right readout: frametime + VRAM
    let vram_txt = d.vram.as_ref().map_or_else(
        || "-".into(),
        |v| format!("{:.1}/{:.1}G", v.used_gb, v.budget_gb),
    );
    let vram_col = if d.vram.as_ref().is_some_and(|v| v.over_budget) { FG_DANGER } else { FG_SOFT };
    let vw = c.text(ir, top_y + 3.5 * k, 10.0 * k, 700, Face::Mono, vram_col, 1.0, Align::Right, &vram_txt);
    let ms_txt = d.frame_ms.map_or_else(|| "-ms".into(), |m| format!("{m:.1}ms"));
    let mw = c.text(ir - vw - 8.0 * k, top_y + 3.5 * k, 10.0 * k, 700, Face::Mono, t.accent2, 1.0, Align::Right, &ms_txt);

    // Mini Skewed Speed-Bars trace in the center gap
    let eq_right = ir - vw - mw - 16.0 * k;
    let eq_w = (eq_right - x).max(0.0);
    if eq_w >= 36.0 * k {
        draw_sf90_skew_trace(&mut c, x, top_y + 1.0 * k, eq_w, 18.0 * k, &d.bars, 14, t.accent, t.accent2, k * 0.85);
    }

    // Sub-row: Render resolution on left, 1% low + GPU% on right
    let sub_y = 36.0 * k;
    draw_sf90_rule(&mut c, pad, ir, sub_y - 3.5 * k, k);
    if let Some(ren) = d.render {
        let r_txt = format!("Render {}", format_render_short(ren));
        c.text(pad, sub_y, 9.2 * k, 600, Face::Mono, FG_MUTED, 0.92, Align::Left, &r_txt);
    }
    let low1_s = d.low1_ms.map_or_else(|| "-".into(), format_fps_only);
    let gpu_s = d.gpu.map_or_else(|| "-".into(), |(b, _)| format!("{b:.0}%"));
    let right_sub = format!("1% {low1_s} fps · GPU {gpu_s}");
    c.text(ir, sub_y, 9.2 * k, 600, Face::Mono, FG_SOFT, 0.92, Align::Right, &right_sub);

    // Optional bottom actionable tip pill when memory limiter fires
    if let Some((short, Some(tip), is_danger)) = &d.limiter {
        let ty = 56.0 * k;
        let th = 19.0 * k;
        let (fill_col, txt_col) = if *is_danger {
            ([248, 113, 113], FG_DANGER_SOFT)
        } else {
            ([251, 191, 36], [254, 240, 138])
        };
        if op > 0.02 {
            c.fill_rrect(pad, ty, c.w as f32 - pad * 2.0, th, 4.0 * k, fill_col, 0.16);
        }
        c.text(pad + 8.0 * k, ty + 3.0 * k, 9.2 * k, 600, Face::Mono, txt_col, 1.0, Align::Left, &format!("Tip: {tip}"));
        let tag = if short.starts_with("VRAM") { "VRAM" } else if short.starts_with("RAM") { "RAM" } else { "MEM" };
        c.text(ir - 6.0 * k, ty + 3.0 * k, 8.8 * k, 700, Face::Mono, txt_col, 0.9, Align::Right, tag);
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
    draw_sf90_shell(&mut c, t, op, 6.0 * k, k);

    let pad = 13.0 * k;
    let inner_w = c.w as f32 - pad * 2.0;
    let mut y = pad;

    // ===== HEADER: GT Twin-Blade W + WHISKEY Ember Pill + // v0.7.9 + Slanted FG Badge =====
    let w_w = 19.5 * k;
    draw_gt_twin_blade_w(&mut c, pad, y + 1.5 * k, w_w, 14.0 * k, t.accent, 1.0);
    let brand_x = pad + w_w + 6.5 * k;
    let brand_txt = "WHISKEY";
    let (brand_tw, _) = c.measure_text(9.6 * k, 700, Face::Sans, brand_txt);
    let brand_pw = brand_tw + 14.0 * k;
    let brand_ph = 17.5 * k;
    c.fill_rrect(brand_x, y, brand_pw, brand_ph, 4.5 * k, t.accent, 0.22);
    c.stroke_rrect(brand_x + 0.5, y + 0.5, brand_pw - 1.0, brand_ph - 1.0, 4.5 * k, (1.0 * k).max(1.0), t.accent, 0.48);
    c.text(brand_x + brand_pw * 0.5, y + 2.5 * k, 9.6 * k, 700, Face::Sans, t.accent2, 1.0, Align::Center, brand_txt);
    let ver_txt = format!("// {}", whiskey_version());
    c.text(brand_x + brand_pw + 6.5 * k, y + 2.5 * k, 9.6 * k, 600, Face::Sans, FG_MUTED, 0.90, Align::Left, &ver_txt);
    let badge = fg_badge_label(d);
    let is_fg = d.fg_fps.is_some();
    let (badge_w, _) = c.measure_text(9.2 * k, 700, Face::Mono, &badge);
    let pill_w = badge_w + 14.0 * k;
    let pill_h = 17.0 * k;
    let pill_x = pad + inner_w - pill_w - 2.0 * k;
    if is_fg {
        c.fill_skew_rect(pill_x, y, pill_w, pill_h, 3.8 * k, t.accent, 0.96);
        c.text(pill_x + pill_w * 0.5, y + 2.5 * k, 9.2 * k, 700, Face::Mono, FG_DARK_INK, 1.0, Align::Center, &badge);
    } else {
        c.fill_skew_rect(pill_x, y, pill_w, pill_h, 3.8 * k, [255, 255, 255], 0.12);
        c.text(pill_x + pill_w * 0.5, y + 2.5 * k, 9.2 * k, 700, Face::Mono, FG_PRIMARY, 0.95, Align::Center, &badge);
    }
    y += 22.0 * k + 8.0 * k;

    // ===== BLOCK 1: 3 Slanted SF90 Hero Cells (FPS+REAL | FRAMETIME | VRAM) =====
    let cell_h = 64.0 * k;
    let gap = 7.0 * k;
    let c1_w = (inner_w - gap * 2.0) * 0.42;
    let c2_w = (inner_w - gap * 2.0) * 0.29;
    let c3_w = (inner_w - gap * 2.0) - c1_w - c2_w;
    let skew_c = 7.5 * k;

    // Cell 1: Shown + Real FPS + Render
    let c1_x = pad + 3.0 * k;
    c.fill_skew_rect(c1_x, y, c1_w, cell_h, skew_c, t.accent, if op > 0.02 { 0.14 } else { 0.0 });
    c.fill_skew_rect(c1_x, y, (2.5 * k).max(2.0), cell_h, skew_c, t.accent, 0.96);
    let lbl1 = if d.fg_fps.is_some() { "SHOWN · REAL FPS" } else { "NATIVE FPS" };
    c.text(c1_x + 10.0 * k, y + 6.0 * k, 8.2 * k, 700, Face::Mono, t.accent, 0.95, Align::Left, lbl1);
    let hero_fps = d.fg_fps.or(d.fps);
    let fps_str = hero_fps.map_or_else(|| "--".into(), |f| format!("{:.0}", f.clamp(0.0, 999.0)));
    let fw = c.text(c1_x + 9.0 * k, y + 17.0 * k, 24.0 * k, 700, Face::Sans, FG_PRIMARY, 1.0, Align::Left, &fps_str);
    if let (Some(base), Some(_)) = (d.fps, d.fg_fps) {
        let real_txt = format!("{base:.0} REAL");
        let rx = c1_x + 9.0 * k + fw + 6.0 * k;
        let (rtw, _) = c.measure_text(8.8 * k, 700, Face::Mono, &real_txt);
        c.fill_rrect(rx, y + 25.0 * k, rtw + 8.0 * k, 15.0 * k, 2.5 * k, t.accent, 0.20);
        c.text(rx + 4.0 * k, y + 27.0 * k, 8.8 * k, 700, Face::Mono, t.accent2, 1.0, Align::Left, &real_txt);
    }
    if let Some(ren) = d.render {
        let r_txt = format_render_short(ren);
        c.text(c1_x + 10.0 * k, y + 47.0 * k, 8.6 * k, 600, Face::Mono, FG_MUTED, 0.92, Align::Left, &r_txt);
    }

    // Cell 2: Frametime + Spike
    let c2_x = c1_x + c1_w + gap;
    c.fill_skew_rect(c2_x, y, c2_w, cell_h, skew_c, [255, 255, 255], if op > 0.02 { 0.045 } else { 0.0 });
    c.fill_skew_rect(c2_x, y, (2.0 * k).max(1.5), cell_h, skew_c, [255, 255, 255], 0.16);
    c.text(c2_x + 9.0 * k, y + 6.0 * k, 8.2 * k, 700, Face::Mono, FG_MUTED, 0.92, Align::Left, "FRAMETIME");
    let ms_txt = d.frame_ms.map_or_else(|| "-".into(), |m| format!("{m:.1}ms"));
    c.text(c2_x + 9.0 * k, y + 21.0 * k, 16.0 * k, 700, Face::Mono, FG_PRIMARY, 1.0, Align::Left, &ms_txt);
    let spike_txt = d.longest_ms.map_or_else(|| "SPIKE -".into(), |m| format!("SPIKE {m:.0}ms"));
    c.text(c2_x + 9.0 * k, y + 47.0 * k, 8.6 * k, 700, Face::Mono, t.accent2, 0.95, Align::Left, &spike_txt);

    // Cell 3: VRAM + Target
    let c3_x = c2_x + c2_w + gap;
    c.fill_skew_rect(c3_x, y, c3_w - 3.0 * k, cell_h, skew_c, [255, 255, 255], if op > 0.02 { 0.045 } else { 0.0 });
    c.fill_skew_rect(c3_x, y, (2.0 * k).max(1.5), cell_h, skew_c, [255, 255, 255], 0.16);
    c.text(c3_x + 9.0 * k, y + 6.0 * k, 8.2 * k, 700, Face::Mono, FG_MUTED, 0.92, Align::Left, "VRAM");
    let (v_main, v_sub, v_col) = match &d.vram {
        Some(v) => (
            format!("{:.1}/{:.1}G", v.used_gb, v.budget_gb),
            v.target_gb.map_or_else(|| "BUDGET".into(), |tg| format!("TGT {tg:.1}G")),
            if v.over_budget { FG_DANGER } else { t.accent2 },
        ),
        None => ("-".into(), "-".into(), FG_MUTED),
    };
    c.text(c3_x + 9.0 * k, y + 21.0 * k, 14.5 * k, 700, Face::Mono, v_col, 1.0, Align::Left, &v_main);
    c.text(c3_x + 9.0 * k, y + 47.0 * k, 8.6 * k, 600, Face::Mono, FG_MUTED, 0.92, Align::Left, &v_sub);
    y += cell_h + 8.0 * k;

    // ===== BLOCK 2: Frame Trace B (SF90 Skewed Speed-Bars -12°) =====
    let has_tip = d.limiter.as_ref().is_some_and(|l| l.1.is_some());
    let trace_h = (78.0 + if has_tip { 24.0 } else { 0.0 }) * k;
    draw_sf90_well(&mut c, op, pad, y, inner_w, trace_h, 5.0 * k, k);
    let tx = pad + 10.0 * k;
    let tr = pad + inner_w - 10.0 * k;

    c.text(tx, y + 6.5 * k, 8.8 * k, 700, Face::Mono, FG_MUTED, 0.92, Align::Left, "FRAME TRACE");
    if let Some(ms) = d.low1_ms {
        c.text(tr, y + 6.5 * k, 8.8 * k, 700, Face::Mono, t.accent2, 1.0, Align::Right, &format!("P99 {ms:.0}ms"));
    }

    draw_sf90_skew_trace(&mut c, tx, y + 20.0 * k, tr - tx, 38.0 * k, &d.bars, 36, t.accent, t.accent2, k);

    let stat_y = y + 62.0 * k;
    let low1 = d.low1_ms.map_or_else(|| "-".into(), format_fps_only);
    let low01 = d.low01_ms.map_or_else(|| "-".into(), format_fps_only);
    let l1_w = c.text(tx, stat_y, 9.2 * k, 600, Face::Mono, FG_MUTED, 0.9, Align::Left, "1% LOW ");
    c.text(tx + l1_w, stat_y, 9.2 * k, 700, Face::Mono, FG_PRIMARY, 1.0, Align::Left, &low1);

    let mid_x = pad + inner_w * 0.42;
    let l01_w = c.text(mid_x, stat_y, 9.2 * k, 600, Face::Mono, FG_MUTED, 0.9, Align::Left, "0.1% LOW ");
    c.text(mid_x + l01_w, stat_y, 9.2 * k, 700, Face::Mono, FG_PRIMARY, 1.0, Align::Left, &low01);

    let fg_mult_txt = match (d.fps, d.fg_fps) {
        (Some(b), Some(f)) if b > 1.0 && f > b * 1.2 => format!("FG {:.1}x", (f / b).clamp(1.5, 6.0)),
        _ => "NATIVE".into(),
    };
    c.text(tr, stat_y, 9.2 * k, 700, Face::Mono, t.accent, 0.98, Align::Right, &fg_mult_txt);

    if let Some((_, Some(tip), is_danger)) = &d.limiter {
        let tip_y = y + 78.0 * k;
        let tip_h = 19.0 * k;
        let (bg_c, fg_c) = if *is_danger { ([248, 113, 113], FG_DANGER_SOFT) } else { ([251, 191, 36], [254, 240, 138]) };
        if op > 0.02 {
            c.fill_rrect(tx, tip_y, tr - tx, tip_h, 4.0 * k, bg_c, 0.15);
        }
        c.text(tx + 7.0 * k, tip_y + 3.0 * k, 9.2 * k, 600, Face::Mono, fg_c, 1.0, Align::Left, &format!("TIP: {tip}"));
    }
    y += trace_h + 8.0 * k;

    // ===== BLOCK 3: Compact 3-Column Horizontal Bars (GPU | CPU | VRAM) =====
    let col3_gap = 10.0 * k;
    let col3_w = (inner_w - col3_gap * 2.0) / 3.0;
    let bar_h = 4.5 * k;

    // GPU
    let gpu_pct = d.gpu.map_or(0.0, |(b, _)| b);
    let gpu_txt = d.gpu.map_or_else(|| "-".into(), |(b, _)| format!("{b:.0}%"));
    c.text(pad, y, 9.2 * k, 700, Face::Mono, FG_MUTED, 0.95, Align::Left, "GPU");
    c.text(pad + col3_w, y, 9.5 * k, 700, Face::Mono, FG_PRIMARY, 1.0, Align::Right, &gpu_txt);
    draw_sf90_bar(&mut c, pad, y + 15.0 * k, col3_w, bar_h, gpu_pct, t.accent, true, None, k);

    // CPU
    let cpu_x = pad + col3_w + col3_gap;
    let (cpu_pct, cpu_txt, cpu_col) = match d.cpu {
        Some((own, pc, _)) => (own.max(pc), format!("{own:.0}%"), if pc >= 90.0 { FG_WARN } else { FG_PRIMARY }),
        None => (0.0, "-".into(), FG_MUTED),
    };
    c.text(cpu_x, y, 9.2 * k, 700, Face::Mono, FG_MUTED, 0.95, Align::Left, "CPU");
    c.text(cpu_x + col3_w, y, 9.5 * k, 700, Face::Mono, cpu_col, 1.0, Align::Right, &cpu_txt);
    draw_sf90_bar(&mut c, cpu_x, y + 15.0 * k, col3_w, bar_h, cpu_pct, t.accent, false, None, k);

    // VRAM with WDDM budget notch
    let vram_x = cpu_x + col3_w + col3_gap;
    let (vram_pct, vram_txt, vram_col, vram_mark) = match &d.vram {
        Some(v) => {
            let denom = v.budget_gb.max(v.used_gb).max(0.1);
            let pct = (v.used_gb / denom * 100.0) as f32;
            let mark = Some((v.budget_gb / denom).clamp(0.1, 1.0) as f32);
            (pct, format!("{:.1}G", v.used_gb), if v.over_budget { FG_DANGER } else { t.accent2 }, mark)
        }
        None => (0.0, "-".into(), FG_MUTED, None),
    };
    c.text(vram_x, y, 9.2 * k, 700, Face::Mono, t.accent, 0.95, Align::Left, "VRAM");
    c.text(vram_x + col3_w, y, 9.5 * k, 700, Face::Mono, vram_col, 1.0, Align::Right, &vram_txt);
    draw_sf90_bar(&mut c, vram_x, y + 15.0 * k, col3_w, bar_h, vram_pct, t.accent, true, vram_mark, k);
    y += 26.0 * k;

    // Optional Frame Warp detail rows
    for (lbl, val, tone_v) in &d.framewarp {
        let col = match tone_v {
            Tone::Rgb(rgb) => *rgb,
            Tone::Fixed => FG_WARN,
            Tone::Dim => FG_MUTED,
            _ => t.accent2,
        };
        c.text(pad, y, 9.5 * k, 600, Face::Mono, FG_MUTED, 0.9, Align::Left, lbl);
        c.text(pad + inner_w, y, 9.5 * k, 700, Face::Mono, col, 1.0, Align::Right, val);
        y += 16.0 * k;
    }

    // ===== BLOCK 4: Hairline Divider + 2-Column VRAM Pools + Footer =====
    y += 4.0 * k;
    draw_sf90_rule(&mut c, pad, pad + inner_w, y, k);
    y += 7.0 * k;

    if let Some(v) = &d.vram {
        let shown_pools = v.pools.len().min(6);
        let col_gap = 16.0 * k;
        let col_w = (inner_w - col_gap) * 0.5;
        let sq = (5.0 * k).max(3.5);
        for pair in (0..shown_pools).step_by(2) {
            for col_i in 0..2 {
                let idx = pair + col_i;
                if idx >= shown_pools {
                    break;
                }
                let (name, sz, col) = &v.pools[idx];
                let cx0 = pad + col_i as f32 * (col_w + col_gap);
                let cx1 = cx0 + col_w;
                c.fill_rect(cx0, y + 3.5 * k, sq, sq, *col, 0.96);
                c.text(cx0 + sq + 6.0 * k, y, 9.2 * k, 600, Face::Mono, FG_MUTED, 0.95, Align::Left, short_pool_name(name));
                c.text(cx1, y, 9.2 * k, 700, Face::Mono, FG_PRIMARY, 1.0, Align::Right, sz);
            }
            y += 15.0 * k;
        }
    }

    draw_sf90_rule(&mut c, pad, pad + inner_w, y + 1.0 * k, k);
    y += 5.0 * k;
    let left_footer = match &d.vram {
        Some(v) => format!("RAM {:.1}G · DXGI {:.1}G", d.ram_gb, v.budget_gb),
        None => format!("RAM {:.1}G", d.ram_gb),
    };
    c.text(pad, y, 9.0 * k, 600, Face::Mono, FG_MUTED, 0.88, Align::Left, &left_footer);
    let pipe_str = match d.compiling {
        Some((making, queued)) => format!("PSO {} (+{})", format_commas(d.pipelines_total), making + queued),
        None => format!("PSO {}", format_commas(d.pipelines_total)),
    };
    c.text(pad + inner_w, y, 9.0 * k, 700, Face::Mono, t.accent2, 0.95, Align::Right, &pipe_str);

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
