//! The small performance panel: compact 3-row Whiskey HUD box
//! Row 1: <FPS> (<FG>) fps       <ms> ms
//! Row 2: Render    <rw>x<rh> > <ow>x<oh>
//! Row 3: 1% low       <1%> fps   <1%ms> ms

use super::super::panels::{self, Part};
use super::canvas::{Align, Canvas};
use super::paint::{O_AMBER, O_CYAN, O_LABEL, O_WHITE, Snapshot};

/// The reference's height: layouts are drawn for a screen of this many pixels and scaled to the
/// screen's own.
const REF_H: f32 = 941.0;

/// Reference units to pixels for a screen `height` high.
pub(super) fn scale(height: u32) -> f32 {
    (height as f32 / REF_H).max(0.5)
}

/// The small panel: ultra-compact 3-row Whiskey card.
pub(super) fn paint(s: &Snapshot, height: u32) -> Canvas {
    let k = scale(height) * panels::scale();
    let fg_mult = s.generation.0.max(s.fg_configured);
    let fg_val = if s.generation.0 > 1 {
        s.screen_fps
    } else if fg_mult > 1 {
        s.fps * f64::from(fg_mult)
    } else {
        0.0
    };

    let show_detail = panels::shows(Part::SmallDetail);
    let card_w: f32 = 258.0;
    let pad_x: f32 = 12.0;
    let pad_top: f32 = 9.0;
    let pad_bot: f32 = 8.0;
    let head_h: f32 = 26.0;
    let row_h: f32 = 19.0;
    let card_h: f32 = if show_detail {
        pad_top + head_h + row_h * 2.0 + pad_bot
    } else {
        pad_top + head_h + pad_bot
    };

    let w = (card_w * k).ceil() as u32;
    let h = (card_h * k).ceil() as u32;
    let mut c = Canvas::new(w, h);
    c.k = k;

    // Subtle Whiskey amber top accent bar (2px)
    let bar_h = (2.0 * k).round().max(1.0) as u32;
    for y in 0..bar_h.min(h) {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            if idx + 3 < c.px.len() {
                c.px[idx] = O_AMBER[0];
                c.px[idx + 1] = O_AMBER[1];
                c.px[idx + 2] = O_AMBER[2];
                c.px[idx + 3] = 255;
            }
        }
    }

    // Row 1: Big bold FPS + always-on (FG) + dim "fps" | right: frame time in Whiskey amber
    let mut x = pad_x;
    let fps_str = format!("{:.0}", s.fps);
    x += c.text(
        x * k,
        (pad_top - 1.0) * k,
        22.0 * k,
        700,
        O_WHITE,
        1.0,
        Align::Left,
        &fps_str,
    ) / k;
    x += 7.0;

    if fg_mult > 1 {
        let fg_str = format!("({:.0})", fg_val);
        x += c.text(
            x * k,
            (pad_top + 4.0) * k,
            14.5 * k,
            700,
            O_CYAN,
            1.0,
            Align::Left,
            &fg_str,
        ) / k;
        x += 6.0;
    }

    c.text(
        x * k,
        (pad_top + 4.0) * k,
        14.0 * k,
        400,
        O_LABEL,
        1.0,
        Align::Left,
        "fps",
    );

    let ms_str = format!("{:.1} ms", s.frame_ms);
    c.text(
        (card_w - pad_x) * k,
        (pad_top + 4.0) * k,
        14.5 * k,
        600,
        O_AMBER,
        1.0,
        Align::Right,
        &ms_str,
    );

    if show_detail {
        // Row 2: Render   960x540 > 1920x1080
        let y2 = pad_top + head_h;
        c.text(
            pad_x * k,
            y2 * k,
            13.5 * k,
            400,
            O_LABEL,
            1.0,
            Align::Left,
            "Render",
        );
        let (rw, rh) = s.render_size;
        let (ow, oh) = s.output_size;
        let res_str = format!("{rw}x{rh} > {ow}x{oh}");
        c.text(
            (card_w - pad_x) * k,
            y2 * k,
            13.5 * k,
            600,
            O_AMBER,
            1.0,
            Align::Right,
            &res_str,
        );

        // Row 3: 1% low     28 fps   35.7 ms
        let y3 = pad_top + head_h + row_h;
        c.text(
            pad_x * k,
            y3 * k,
            13.5 * k,
            400,
            O_LABEL,
            1.0,
            Align::Left,
            "1% low",
        );
        let low_str = if s.counted && s.low1_fps > 0.0 {
            let low_ms = 1000.0 / s.low1_fps;
            if low_ms >= 99.95 {
                format!("{:.0} fps   {:.0} ms", s.low1_fps, low_ms)
            } else {
                format!("{:.0} fps   {:.1} ms", s.low1_fps, low_ms)
            }
        } else {
            "--".into()
        };
        c.text(
            (card_w - pad_x) * k,
            y3 * k,
            13.5 * k,
            600,
            O_AMBER,
            1.0,
            Align::Right,
            &low_str,
        );
    }

    c
}
