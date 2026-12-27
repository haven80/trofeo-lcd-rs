//! The `procs` element of a free layout (3.20.0): the programs that use the most processor
//! (`sort=cpu`) or memory (`sort=ram`) right now, one row each: the name on the left, the value
//! on the right and a thin bar under them. The list is read by a thread of its own (see
//! `trofeo_lcd::procs`), so drawing it costs a few small texts.

use super::*;
use trofeo_lcd::procs::{self, Sort};

type Area = (u32, u32, u32, u32);

/// The biggest text scale that keeps `text` within `max_w` and `max_h` pixels.
fn fit_box(text: &str, max_w: f32, max_h: f32) -> u32 {
    let mut scale = 60u32;
    while scale > 1 && (Framebuffer::text_width(text, scale) as f32 > max_w || Framebuffer::text_height(scale) as f32 > max_h) {
        scale -= 1;
    }
    scale
}

/// `text` cut so that it fits in `max_w` pixels at `scale` (a `.` at the end when it was cut).
fn shorten(text: &str, scale: u32, max_w: f32) -> String {
    if Framebuffer::text_width(text, scale) as f32 <= max_w {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while chars.len() > 1 {
        chars.pop();
        let t: String = chars.iter().collect::<String>() + ".";
        if Framebuffer::text_width(&t, scale) as f32 <= max_w {
            return t;
        }
    }
    String::new()
}

/// The rows of the element: `(name, value with its unit, bar 0-1)`.
fn lines(e: &Element) -> Vec<(String, String, f32)> {
    let o = &opts().top;
    let n = if e.count == 0 { o.count } else { e.count }.clamp(1, 10) as usize;
    let view = procs::top(e.sort, o, n);
    let pixel = trofeo_lcd::text_style().0 == trofeo_lcd::TextFont::Pixel;
    view.rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let name = row.label(i, o.hide_names);
            let name = if pixel { name.to_uppercase() } else { name };
            if e.sort == Sort::Cpu {
                let v = row.cpu_shown(view.cores, o.per_core);
                let value = if v >= 10.0 { format!("{v:.0}%") } else { format!("{v:.1}%") };
                (name, value, (v / 100.0).clamp(0.0, 1.0))
            } else {
                let (v, u) = procs::mem_parts(row.mem_mb);
                (name, format!("{v}{u}"), (row.mem_mb as f32 / view.total_mb.max(1) as f32).clamp(0.0, 1.0))
            }
        })
        .collect()
}

pub fn draw_procs(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), text_color: Rgb) {
    let (x, y, w, h) = rect;
    if w < 30.0 || h < 12.0 {
        return;
    }
    let rows = lines(e);
    if rows.is_empty() {
        return;
    }
    let _font = FontGuard::new(e);
    let ink = e.color.unwrap_or(text_color);
    let bar = e.color2.unwrap_or(ink);
    // the room of a row follows the number asked for, not the number found
    let n = (if e.count == 0 { opts().top.count } else { e.count }).clamp(1, 10) as f32;
    let row_h = h / n;
    // the text takes about half of a row, the bar a tenth, the rest is air; the size is the same
    // for every list of the same width (it does not depend on the values), so two lists side by
    // side match, and it leaves room for a name of about ten letters and a value like 88.8GB
    let scale = fit_box("Mg", w, row_h * 0.52).min(fit_box("ABCDEFGHIJ 88.8GB", w, row_h)).max(1);
    let th = Framebuffer::text_height(scale) as f32;
    let bar_h = (row_h * 0.09).clamp(1.0, 6.0).round();
    for (i, (name, value, frac)) in rows.iter().enumerate() {
        let ry = y + i as f32 * row_h;
        let gap = (row_h * 0.12).max(2.0);
        let ty = ry + (row_h - th - gap - bar_h) * 0.45;
        let vw = Framebuffer::text_width(value, scale) as f32;
        put_text(fb, area, x + w - vw, ty, value, ink, scale);
        let name = shorten(name, scale, (w - vw - th * 0.8).max(8.0));
        put_text(fb, area, x, ty, &name, ink, scale);
        let by = ty + th + gap;
        blend_rect(fb, area, x, by, w, bar_h, e.back, 1.0);
        let fw = (w * frac).round();
        if fw >= 1.0 {
            blend_rect(fb, area, x, by, fw, bar_h, bar, 1.0);
        }
    }
}
