//! Four quiet layouts of the same family as `deck`, `cards`, `orbit` and `console`: they show the
//! same panels (`cpu`, `gpu`, `ram`, `net`, ...) and share the `dash_*` look (theme, colours,
//! history, background), each with a few options of its own.
//!
//! * `blueprint` - a technical drawing: corner marks, a faint dot grid, a ruled header, a thin line
//!   graph with a scale, and the readings joined to their values by dotted leaders.
//! * `dots`      - a dot matrix: the history is a histogram made of dots, the value is big and light.
//! * `lanes`     - one lane per device, side by side with its value on the left, a graph across
//!   the middle and the readings on the right.
//! * `pillars`   - a tall capsule per device that fills to its load, with the value beside it.

use super::*;

type R = (f32, f32, f32, f32);

// ------------------------------------------------------------------ options

macro_rules! choice {
    ($(#[$m:meta])* $name:ident { $($var:ident = $text:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name { $($var),+ }
        impl $name {
            pub const NAMES: &'static str = concat!($($text, " | "),+);
            pub fn parse(s: &str) -> Option<$name> {
                match s.trim().to_ascii_lowercase().as_str() { $($text => Some($name::$var),)+ _ => None }
            }
        }
    };
}

choice! {
    /// The frame of every panel of `blueprint`.
    BlueprintFrame { Corners = "corners", Box = "box", None = "none" }
}
choice! {
    /// The dots of `dots`.
    DotShape { Round = "round", Square = "square" }
}
choice! {
    /// The graph of a lane.
    LaneGraph { Area = "area", Line = "line", Bars = "bars" }
}

// ------------------------------------------------------------------ shared pieces

/// The plate and outline round the whole screen (the same as `deck`).
fn frame(p: &mut Painter, c: &Ctx, area: R) {
    let (_, _, w, h) = area;
    let radius = (h.min(w) * 0.06).clamp(10.0, 26.0);
    let (plate_rgb, plate_alpha) = plate(c.s);
    let (line, outline_a, _) = line_style(c.s);
    if plate_alpha > 0 {
        p.layer.fill_rrect_solid(area, radius, plate_rgb, plate_alpha);
    }
    p.layer.stroke_rrect(area, radius, 1.5, line, outline_a);
}

/// The room of each panel: side by side, or one under the other on a portrait panel.
fn cells(area: R, weights: &[f32]) -> Vec<R> {
    let (x, y, w, h) = area;
    let inset = (h.min(w) * 0.025).clamp(4.0, 14.0);
    let (x, y, w, h) = (x + inset, y + inset, (w - 2.0 * inset).max(1.0), (h - 2.0 * inset).max(1.0));
    if is_portrait(area) {
        split(h as u32, 0, weights).into_iter().map(|(off, sh)| (x, y + off as f32, w, sh as f32)).collect()
    } else {
        split(w as u32, 0, weights).into_iter().map(|(off, sw)| (x + off as f32, y, sw as f32, h)).collect()
    }
}

fn weights(panels: &[Panel]) -> Vec<f32> {
    panels.iter().map(|q| q.kind.weight()).collect()
}

fn hair(p: &mut Painter, x: f32, y: f32, w: f32, rgb: Rgb, alpha: u8) {
    p.layer.fill_rrect_solid((x, y.round(), w.max(0.0), 1.0), 0.0, rgb, alpha);
}

fn vhair(p: &mut Painter, x: f32, y: f32, h: f32, rgb: Rgb, alpha: u8) {
    p.layer.fill_rrect_solid((x.round(), y, 1.0, h.max(0.0)), 0.0, rgb, alpha);
}

/// A panel that is text, not a number: the clock, the music, the drives.
fn is_textual(panel: &Panel) -> bool {
    panel.text || matches!(panel.kind, PKind::Clock | PKind::Drives | PKind::TopCpu | PKind::TopRam)
}

/// The panels without a number: title, then the clock / track / drives.
fn text_panel(p: &mut Painter, c: &Ctx, panel: &Panel, idx: usize, (x, y, w, h): R) {
    let pad = (h.min(w * 0.6) * 0.1).clamp(9.0, 26.0);
    let inner = (w - 2.0 * pad).max(10.0);
    let ink = c.text;
    let acc = accent(c.s, idx);
    let lcap = (h * 0.075).clamp(8.0, 17.0);
    let lbase = y + pad + lcap;
    p.layer.dot(x + pad + lcap * 0.3, lbase - lcap * 0.5, lcap * 0.3, acc, 255);
    p.text(x + pad + lcap * 0.9, lbase, &clip(p, &panel.title, lcap, inner - lcap, W::Medium), lcap, W::Medium, ink, 175);
    if panel.kind == PKind::Drives {
        drives::draw(p, c, panel, idx, (x, y, h), pad, inner, lbase, lcap, ink, is_light(c.s));
        return;
    }
    if matches!(panel.kind, PKind::TopCpu | PKind::TopRam) {
        top::draw(p, c, panel, acc, (x, y, h), pad, inner, lbase, lcap, ink, is_light(c.s));
        return;
    }
    let tw = if p.font == FontStyle::Smooth { W::Light } else { W::Regular };
    let top = lbase + pad * 0.5;
    let avail = (y + h - pad - top).max(12.0);
    if panel.text {
        let cap = (avail * 0.3).clamp(10.0, lcap * 2.4);
        p.text(x + pad, top + cap * 1.5, &clip(p, &panel.hero, cap, inner, W::Regular), cap, W::Regular, ink, 255);
        return;
    }
    let cap = p.fit(&panel.hero, avail * 0.5, inner, tw);
    let base = top + cap * 1.1;
    p.text(x + pad, base, &panel.hero, cap, tw, ink, 255);
    let sc = lcap * 1.05;
    let mut ly = base + sc * 1.9;
    if !panel.sub.is_empty() {
        p.text(x + pad, ly, &clip(p, &panel.sub, sc, inner, W::Regular), sc, W::Regular, ink, 160);
        ly += sc * 1.9 + pad * 0.3;
    }
    for (i, line) in panel.lines.iter().enumerate() {
        if ly > y + h - pad * 0.6 {
            break;
        }
        p.text(x + pad, ly, &clip(p, line, sc * 1.1, inner, W::Regular), sc * 1.1, W::Regular, ink, if i == 0 { 230 } else { 170 });
        ly += sc * 2.0;
    }
}

/// The history as numbers from 0 (the lowest) to 1 (the highest), `n` of them, the newest last.
fn resample(data: &[f32], span_min: f32, n: usize) -> Vec<f32> {
    if data.is_empty() || n == 0 {
        return Vec::new();
    }
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for v in data {
        lo = lo.min(*v);
        hi = hi.max(*v);
    }
    let span = (hi - lo).max(span_min).max(0.0001);
    let mid = (hi + lo) / 2.0;
    let lo = mid - span / 2.0;
    (0..n)
        .map(|i| {
            let f = if n == 1 { 1.0 } else { i as f32 / (n - 1) as f32 };
            let src = f * (data.len() - 1) as f32;
            let (a, b) = (src.floor() as usize, (src.floor() as usize + 1).min(data.len() - 1));
            let v = data[a] + (data[b] - data[a]) * (src - a as f32);
            ((v - lo) / span).clamp(0.0, 1.0)
        })
        .collect()
}

/// A reading with its value on the far side of a dotted leader.
fn leader_row(p: &mut Painter, st: &Stat, x: f32, base: f32, w: f32, cap: f32, ink: Rgb) {
    let vw = vu_width(p, &st.value, &st.unit, cap, W::Regular);
    let lw = p.text(x, base, &clip(p, &st.label, cap * 0.85, (w - vw) * 0.6, W::Regular), cap * 0.85, W::Regular, ink, 140);
    value_unit(p, x + w - vw, base, &st.value, &st.unit, cap, W::Regular, ink, 235, 140);
    let (a, b) = (x + lw + cap * 0.6, x + w - vw - cap * 0.6);
    let mut dx = a;
    while dx < b {
        p.layer.dot(dx, base - cap * 0.18, 0.7, ink, 62);
        dx += cap * 0.55;
    }
}

fn tw(p: &Painter) -> W {
    if p.font == FontStyle::Smooth { W::Light } else { W::Regular }
}

// ------------------------------------------------------------------ blueprint

pub(super) fn draw_blueprint(p: &mut Painter, c: &Ctx, panels: &[Panel], area: R) {
    if panels.is_empty() {
        return;
    }
    frame(p, c, area);
    for (i, (panel, rect)) in panels.iter().zip(cells(area, &weights(panels))).enumerate() {
        blueprint_cell(p, c, panel, i, rect);
    }
}

fn blueprint_cell(p: &mut Painter, c: &Ctx, panel: &Panel, idx: usize, (x, y, w, h): R) {
    let g = (w.min(h) * 0.03).clamp(3.0, 10.0);
    let (x, y, w, h) = (x + g, y + g, w - 2.0 * g, h - 2.0 * g);
    if w < 70.0 || h < 60.0 {
        return;
    }
    let ink = c.text;
    let acc = accent(c.s, idx);
    // the frame: four corner marks, or a thin box
    match c.s.blueprint_frame {
        BlueprintFrame::Corners => {
            let len = (w.min(h) * 0.09).clamp(8.0, 24.0);
            for (cx, cy, sx, sy) in [(x, y, 1.0, 1.0), (x + w, y, -1.0, 1.0), (x, y + h, 1.0, -1.0), (x + w, y + h, -1.0, -1.0)] {
                let hx = if sx > 0.0 { cx } else { cx - len };
                let vy = if sy > 0.0 { cy } else { cy - len };
                p.layer.fill_rrect_solid((hx, cy - if sy > 0.0 { 0.0 } else { 1.5 }, len, 1.5), 0.0, ink, 150);
                p.layer.fill_rrect_solid((cx - if sx > 0.0 { 0.0 } else { 1.5 }, vy, 1.5, len), 0.0, ink, 150);
            }
        }
        BlueprintFrame::Box => p.layer.stroke_rrect((x, y, w, h), 0.0, 1.0, ink, 60),
        BlueprintFrame::None => {}
    }
    // a faint dot grid
    if c.s.blueprint_grid {
        let step = (w.min(h) * 0.07).clamp(10.0, 22.0);
        let mut gy = y + step;
        while gy < y + h - step * 0.5 {
            let mut gx = x + step;
            while gx < x + w - step * 0.5 {
                p.layer.dot(gx, gy, 0.95, ink, 52);
                gx += step;
            }
            gy += step;
        }
    }
    if is_textual(panel) {
        text_panel(p, c, panel, idx, (x, y, w, h));
        return;
    }
    let pad = (w.min(h) * 0.075).clamp(9.0, 24.0);
    let inner = w - 2.0 * pad;
    // the header: number, name, a ruled line with a short accent segment
    let lcap = (h * 0.06).clamp(8.0, 16.0);
    let hbase = y + pad + lcap;
    let num = format!("{:02}", idx + 1);
    let nw = p.text(x + pad, hbase, &num, lcap, W::Medium, acc, 255);
    let title_x = x + pad + nw + lcap * 0.9;
    let head = if panel.sub.is_empty() || panel.kind == PKind::Fans { panel.title.clone() } else { format!("{}  {}", panel.title, panel.sub) };
    p.text(title_x, hbase, &clip(p, &head, lcap, x + w - pad - title_x, W::Medium), lcap, W::Medium, ink, 210);
    let rule_y = hbase + lcap * 0.7;
    hair(p, x + pad, rule_y, inner, ink, 48);
    p.layer.fill_rrect_solid((x + pad, rule_y.round() - 0.5, (inner * 0.16).max(8.0), 2.0), 0.0, acc, 255);
    let (bx, by) = (x + pad, rule_y + pad * 0.7);
    let (bw, bh) = (inner, (y + h - pad - by).max(10.0));
    let wide = bw > bh * 1.5;
    // value (and readings) on the left, the graph on the right; stacked when the cell is tall
    let stats: Vec<&Stat> = panel.stats.iter().take(3).collect();
    let row = lcap * 1.9;
    // (a tall cell keeps its readings under the graph)
    let under_h = if wide || stats.is_empty() { 0.0 } else { (stats.len() as f32 * row + pad * 0.4).min(bh * 0.3) };
    let (left_w, graph_rect) = if wide {
        let lw = bw * 0.38;
        (lw, (bx + lw + pad, by, bw - lw - pad, bh))
    } else {
        (bw, (bx, by + bh * 0.32, bw, bh * 0.68 - under_h - if under_h > 0.0 { pad * 0.7 } else { 0.0 }))
    };
    let top_h = if wide { bh } else { bh * 0.32 };
    let stats_h = if wide { (stats.len() as f32 * lcap * 1.9).min(bh * 0.5) } else { 0.0 };
    let hero_cap = fit_vu(p, &panel.hero, &panel.unit, ((top_h - stats_h) * 0.72).clamp(14.0, h * 0.34), left_w, tw(p));
    value_unit(p, bx, by + hero_cap * 1.05, &panel.hero, &panel.unit, hero_cap, tw(p), ink, 255, 150);
    if wide {
        let mut ry = by + hero_cap * 1.05 + pad * 0.9 + row * 0.6;
        for st in &stats {
            if ry > by + bh {
                break;
            }
            leader_row(p, st, bx, ry, left_w, lcap, ink);
            ry += row;
        }
    } else if under_h > 0.0 {
        let mut ry = by + bh - under_h + row * 0.75;
        for st in &stats {
            if ry > by + bh + 1.0 {
                break;
            }
            leader_row(p, st, bx, ry, left_w, lcap, ink);
            ry += row;
        }
    }
    let gr = graph_rect;
    if gr.2 < 30.0 || gr.3 < 24.0 {
        return;
    }
    if let Some((data, span)) = graph_data(c, panel) {
        // axes with ticks, the line inside
        let tick = (gr.3 * 0.05).clamp(3.0, 7.0);
        let label_h = if c.s.blueprint_ticks { lcap * 0.9 } else { 0.0 };
        let plot = (gr.0 + 1.0, gr.1, gr.2 - 1.0, gr.3 - label_h - tick - 2.0);
        vhair(p, gr.0, gr.1, plot.3 + tick, ink, 90);
        hair(p, gr.0, plot.1 + plot.3 + 1.0, gr.2, ink, 90);
        if c.s.blueprint_ticks {
            let by_ = plot.1 + plot.3 + 1.0;
            let n = 8;
            for i in 0..=n {
                let tx = gr.0 + gr.2 * i as f32 / n as f32;
                let long = i % 4 == 0;
                vhair(p, tx.min(gr.0 + gr.2 - 1.0), by_, if long { tick * 1.5 } else { tick }, ink, if long { 120 } else { 70 });
            }
            for i in 1..4 {
                let ty = plot.1 + plot.3 * i as f32 / 4.0;
                hair(p, gr.0, ty, tick, ink, 70);
            }
            let cap = lcap * 0.75;
            let base = by_ + tick * 1.5 + cap + 2.0;
            p.text(gr.0, base, &format!("-{}S", c.s.history), cap, W::Regular, ink, 110);
            let nw = p.width("NOW", cap, W::Regular);
            p.text(gr.0 + gr.2 - nw, base, "NOW", cap, W::Regular, ink, 110);
        }
        p.layer.spark((plot.0 + 2.0, plot.1 + 2.0, plot.2 - 4.0, plot.3 - 2.0), &data, span, acc, (h * 0.005).clamp(1.3, 2.4), 22, 255, true);
    } else if let Some(f) = panel.frac {
        // no history: a ruler filled to the value
        let ry = gr.1 + gr.3 * 0.55;
        let tick = (gr.3 * 0.07).clamp(4.0, 10.0);
        hair(p, gr.0, ry, gr.2, ink, 90);
        for i in 0..=10 {
            let tx = gr.0 + (gr.2 - 1.0) * i as f32 / 10.0;
            vhair(p, tx, ry - if i % 5 == 0 { tick * 1.6 } else { tick }, if i % 5 == 0 { tick * 1.6 } else { tick }, ink, if i % 5 == 0 { 120 } else { 70 });
        }
        let fw = (gr.2 * f).max(2.0);
        p.layer.fill_rrect_solid((gr.0, ry - 1.0, fw, 3.0), 1.5, acc, 255);
        p.layer.dot(gr.0 + fw, ry + 0.5, 4.0, acc, 255);
    }
}

// ------------------------------------------------------------------ dots

pub(super) fn draw_dots(p: &mut Painter, c: &Ctx, panels: &[Panel], area: R) {
    if panels.is_empty() {
        return;
    }
    frame(p, c, area);
    let (_, _, _, h) = area;
    let (line, _, hair_a) = line_style(c.s);
    let rects = cells(area, &weights(panels));
    for (i, (panel, rect)) in panels.iter().zip(rects.iter()).enumerate() {
        if i > 0 {
            if is_portrait(area) {
                hair(p, rect.0 + rect.2 * 0.06, rect.1, rect.2 * 0.88, line, hair_a);
            } else {
                vhair(p, rect.0, rect.1 + h * 0.08, rect.3 * 0.84, line, hair_a);
            }
        }
        dots_cell(p, c, panel, i, *rect);
    }
}

fn dots_cell(p: &mut Painter, c: &Ctx, panel: &Panel, idx: usize, (x, y, w, h): R) {
    if w < 60.0 || h < 50.0 {
        return;
    }
    if is_textual(panel) {
        text_panel(p, c, panel, idx, (x, y, w, h));
        return;
    }
    let ink = c.text;
    let acc = accent(c.s, idx);
    let pad = (w.min(h) * 0.08).clamp(9.0, 26.0);
    let inner = w - 2.0 * pad;
    let lcap = (h * 0.055).clamp(8.0, 16.0);
    let lbase = y + pad + lcap;
    // the name, with the reading that goes with it on the right
    let head = clip(p, &panel.title, lcap, inner * 0.7, W::Medium);
    p.text(x + pad, lbase, &head, lcap, W::Medium, ink, 185);
    if !panel.sub.is_empty() && panel.kind != PKind::Fans {
        let sw = p.width(&panel.sub, lcap * 0.9, W::Regular);
        if sw < inner * 0.4 {
            p.text(x + w - pad - sw, lbase, &panel.sub, lcap * 0.9, W::Regular, ink, 120);
        }
    }
    let wide = w > h * 1.5;
    // a wide cell puts the value and the graph side by side
    let (hero_rect, graph_rect, stats_at) = if wide {
        let lw = inner * 0.34;
        ((x + pad, lbase + pad * 0.3, lw, h - 2.0 * pad - lcap), (x + pad + lw + pad, y + pad, inner - lw - pad, h - 2.0 * pad), None)
    } else {
        let top = lbase + pad * 0.4;
        let hero_h = h * 0.26;
        let stats_h = if panel.stats.is_empty() { 0.0 } else { h * 0.2 };
        let gtop = top + hero_h + pad * 0.2;
        ((x + pad, top, inner, hero_h), (x + pad, gtop, inner, (y + h - pad - stats_h - gtop - if stats_h > 0.0 { pad * 0.5 } else { 0.0 }).max(10.0)), Some((y + h - pad - stats_h, stats_h)))
    };
    let cap = fit_vu(p, &panel.hero, &panel.unit, hero_rect.3 * 0.9, hero_rect.2, tw(p));
    value_unit(p, hero_rect.0, hero_rect.1 + cap * 1.02, &panel.hero, &panel.unit, cap, tw(p), ink, 255, 150);
    if let Some((sy, sh)) = stats_at {
        let n = panel.stats.len().min(3);
        if n > 0 && sh > 12.0 {
            let cell = (inner - pad * (n as f32 - 1.0)) / n as f32;
            let vcap = (sh * 0.4).clamp(9.0, 22.0);
            for (i, st) in panel.stats.iter().take(3).enumerate() {
                stat_cell(p, c, x + pad + i as f32 * (cell + pad), sy, cell, st, vcap, ink, 140);
            }
        }
    } else {
        // wide: the readings under the value
        let n = panel.stats.len().min(2);
        let vcap = (h * 0.1).clamp(9.0, 20.0);
        for (i, st) in panel.stats.iter().take(n).enumerate() {
            let sy = hero_rect.1 + cap * 1.02 + pad * 0.5 + i as f32 * vcap * 2.6;
            if sy + vcap * 2.2 < y + h {
                stat_cell(p, c, x + pad, sy, hero_rect.2, st, vcap, ink, 140);
            }
        }
    }
    dot_graph(p, c, panel, graph_rect, acc, ink);
}

/// The history as a histogram of dots (or one row of dots as a meter when there is no history).
fn dot_graph(p: &mut Painter, c: &Ctx, panel: &Panel, (x, y, w, h): R, acc: Rgb, ink: Rgb) {
    if w < 20.0 || h < 12.0 {
        return;
    }
    let history = graph_data(c, panel);
    let rows = if history.is_some() { c.s.dots_rows as usize } else { 3 };
    let pitch = (h / rows as f32).min(w / 4.0).max(3.0);
    let cols = ((w / pitch).floor() as usize).max(2);
    let x0 = x + w - cols as f32 * pitch;
    let y1 = y + h;
    let r = pitch * 0.5 * (c.s.dots_size as f32 / 100.0);
    let square = c.s.dots_shape == DotShape::Square;
    let mut put = |p: &mut Painter, cx: f32, cy: f32, rgb: Rgb, a: u8| {
        if square {
            p.layer.fill_rrect_solid((cx - r, cy - r, r * 2.0, r * 2.0), r * 0.18, rgb, a);
        } else {
            p.layer.dot(cx, cy, r, rgb, a);
        }
    };
    let top = lerp_rgb(acc, (255, 255, 255), 0.45);
    match history {
        Some((data, span)) => {
            let levels = resample(&data, span, cols);
            for (i, v) in levels.iter().enumerate() {
                let lit = ((v * (rows as f32 - 1.0)).round() as usize + 1).min(rows);
                let cx = x0 + (i as f32 + 0.5) * pitch;
                let newest = i + 1 == cols;
                for row in 0..rows {
                    let cy = y1 - (row as f32 + 0.5) * pitch;
                    if row < lit {
                        let t = (row + 1) as f32 / lit as f32;
                        let (rgb, a) = if newest && row + 1 == lit { (top, 255) } else { (acc, (95.0 + 160.0 * t).round() as u8) };
                        put(p, cx, cy, rgb, a);
                    } else {
                        put(p, cx, cy, ink, 20);
                    }
                }
            }
        }
        None => {
            let f = panel.frac.unwrap_or(0.0);
            let lit = (f * cols as f32).round() as usize;
            for i in 0..cols {
                let cx = x0 + (i as f32 + 0.5) * pitch;
                for row in 0..rows {
                    let cy = y1 - (row as f32 + 0.5) * pitch;
                    if i < lit {
                        let t = (i + 1) as f32 / cols as f32;
                        put(p, cx, cy, lerp_rgb(acc, top, t * 0.5), 255);
                    } else {
                        put(p, cx, cy, ink, 20);
                    }
                }
            }
        }
    }
}

// ------------------------------------------------------------------ lanes

pub(super) fn draw_lanes(p: &mut Painter, c: &Ctx, panels: &[Panel], area: R) {
    if panels.is_empty() {
        return;
    }
    frame(p, c, area);
    let (x, y, w, h) = area;
    let inset = (h.min(w) * 0.025).clamp(4.0, 14.0);
    let (x, y, w, h) = (x + inset, y + inset, (w - 2.0 * inset).max(1.0), (h - 2.0 * inset).max(1.0));
    let weights: Vec<f32> = panels.iter().map(|q| if is_textual(q) && q.kind != PKind::Clock { 0.9 } else { 1.0 }).collect();
    let (line, _, hair_a) = line_style(c.s);
    for (i, (panel, (off, lh))) in panels.iter().zip(split(h as u32, 0, &weights)).enumerate() {
        let ly = y + off as f32;
        if i > 0 && c.s.lanes_divider {
            hair(p, x + w * 0.02, ly, w * 0.96, line, hair_a);
        }
        lane(p, c, panel, i, (x, ly, w, lh as f32));
    }
}

fn lane(p: &mut Painter, c: &Ctx, panel: &Panel, idx: usize, (x, y, w, h): R) {
    if w < 80.0 || h < 30.0 {
        return;
    }
    let ink = c.text;
    let acc = accent(c.s, idx);
    let pad = (h.min(w * 0.3) * 0.16).clamp(6.0, 22.0);
    // the marker on the far left
    p.layer.fill_rrect_solid((x + pad * 0.4, y + h * 0.3, 3.0, h * 0.4), 1.5, acc, 255);
    let x = x + pad * 1.3;
    let w = w - pad * 1.3 - pad;
    let narrow = w < h * 2.6;
    let lcap = (h * 0.15).clamp(8.0, 16.0);
    if is_textual(panel) {
        // the clock, the track, the drives: the title above, the text across
        let tx = x + lcap;
        p.layer.dot(x + lcap * 0.3, y + h * 0.3 - lcap * 0.4, lcap * 0.3, acc, 255);
        p.text(tx, y + h * 0.3, &clip(p, &panel.title, lcap, w - lcap, W::Medium), lcap, W::Medium, ink, 175);
        if panel.kind == PKind::Drives {
            let line = format!("{}   {}", panel.hero, panel.drives.iter().map(|d| d.name.clone()).collect::<Vec<_>>().join("  "));
            p.text(x, y + h * 0.72, &clip(p, &line, lcap * 1.5, w, W::Regular), lcap * 1.5, W::Regular, ink, 230);
            return;
        }
        if matches!(panel.kind, PKind::TopCpu | PKind::TopRam) {
            let line = top::one_line(panel);
            let line = if line.is_empty() { "READING...".to_string() } else { line };
            p.text(x, y + h * 0.72, &clip(p, &line, lcap * 1.3, w, W::Regular), lcap * 1.3, W::Regular, ink, 230);
            return;
        }
        let cap = if panel.text { (h * 0.26).min(lcap * 2.0) } else { p.fit(&panel.hero, h * 0.4, w * 0.5, tw(p)) };
        let hero = if panel.text { clip(p, &panel.hero, cap, w, W::Regular) } else { panel.hero.clone() };
        let hw = p.text(x, y + h * 0.78, &hero, cap, if panel.text { W::Regular } else { tw(p) }, ink, 255);
        if !panel.text {
            let sc = lcap * 1.1;
            let mut lx = x + hw + pad * 1.5;
            for line in panel.lines.iter().chain(std::iter::once(&panel.sub)).filter(|l| !l.is_empty()) {
                if lx > x + w - sc * 4.0 {
                    break;
                }
                lx += p.text(lx, y + h * 0.78, &clip(p, line, sc, x + w - lx, W::Regular), sc, W::Regular, ink, 170) + pad * 1.5;
            }
        }
        return;
    }
    // a tall lane (a portrait panel): the name and the value on top, the graph across, the readings under it
    if h > w * 0.42 {
        let head = if panel.sub.is_empty() || panel.kind == PKind::Fans { panel.title.clone() } else { format!("{}  {}", panel.title, panel.sub) };
        p.text(x, y + pad + lcap, &clip(p, &head, lcap, w, W::Medium), lcap, W::Medium, ink, 185);
        let stats: Vec<&Stat> = if c.s.lanes_stats { panel.stats.iter().take(3).collect() } else { Vec::new() };
        let stats_h = if stats.is_empty() { 0.0 } else { (h * 0.2).clamp(24.0, 72.0) };
        let hero_cap = fit_vu(p, &panel.hero, &panel.unit, (h * 0.24).clamp(14.0, 90.0), w, tw(p));
        let hbase = y + pad + lcap + pad * 0.4 + hero_cap * 1.1;
        value_unit(p, x, hbase, &panel.hero, &panel.unit, hero_cap, tw(p), ink, 255, 150);
        let gtop = hbase + pad * 0.7;
        lane_graph(p, c, panel, (x, gtop, w, (y + h - pad - stats_h - pad * 0.4 - gtop).max(0.0)), acc, ink, h * 0.6);
        let n = stats.len();
        if n > 0 {
            let cell = (w - pad * (n as f32 - 1.0)) / n as f32;
            let vcap = (stats_h * 0.42).clamp(9.0, 22.0);
            for (i, st) in stats.iter().enumerate() {
                stat_cell(p, c, x + i as f32 * (cell + pad), y + h - pad - stats_h, cell, st, vcap, ink, 140);
            }
        }
        return;
    }
    // left: the name over the value
    let left_w = if narrow { w * 0.5 } else { (w * 0.2).clamp(110.0, 320.0) };
    let head = if panel.sub.is_empty() || panel.kind == PKind::Fans { panel.title.clone() } else { format!("{}  {}", panel.title, panel.sub) };
    p.text(x, y + h * 0.32, &clip(p, &head, lcap, left_w, W::Medium), lcap, W::Medium, ink, 185);
    let hero_cap = fit_vu(p, &panel.hero, &panel.unit, h * 0.42, left_w, tw(p));
    value_unit(p, x, y + h * 0.32 + pad * 0.5 + hero_cap * 1.15, &panel.hero, &panel.unit, hero_cap, tw(p), ink, 255, 150);
    // right: up to three readings
    let stats: Vec<&Stat> = if c.s.lanes_stats && !narrow { panel.stats.iter().take(3).collect() } else { Vec::new() };
    let cell = (w * 0.11).clamp(64.0, 190.0);
    let right_w = if stats.is_empty() { 0.0 } else { stats.len() as f32 * cell + pad * stats.len() as f32 };
    let vcap = (h * 0.24).clamp(9.0, 24.0);
    for (i, st) in stats.iter().enumerate() {
        let sx = x + w - right_w + i as f32 * (cell + pad) + pad;
        stat_cell(p, c, sx, y + (h - vcap * 1.9) / 2.0, cell, st, vcap, ink, 140);
    }
    // middle: the graph
    let gx = x + left_w + pad * 1.4;
    let gw = x + w - right_w - pad * 0.6 - gx;
    if gw < 40.0 {
        return;
    }
    lane_graph(p, c, panel, (gx, y + h * 0.16, gw, h * 0.68), acc, ink, h);
}

/// The graph of a lane: an area, a line or bars; a track filled to the value when there is no history.
fn lane_graph(p: &mut Painter, c: &Ctx, panel: &Panel, gr: R, acc: Rgb, ink: Rgb, lane_h: f32) {
    if gr.2 < 20.0 || gr.3 < 8.0 {
        return;
    }
    let h = lane_h;
    match graph_data(c, panel) {
        Some((data, span)) => match c.s.lanes_graph {
            LaneGraph::Area => p.layer.spark(gr, &data, span, acc, (h * 0.02).clamp(1.4, 2.4), 90, 255, true),
            LaneGraph::Line => p.layer.spark(gr, &data, span, acc, (h * 0.02).clamp(1.4, 2.4), 0, 255, true),
            LaneGraph::Bars => {
                let bw = (h * 0.045).clamp(2.0, 6.0);
                let gap = bw * 0.7;
                let n = ((gr.2 + gap) / (bw + gap)).floor() as usize;
                let levels = resample(&data, span, n.max(2));
                let n = levels.len();
                for (i, v) in levels.iter().enumerate() {
                    let bh = (gr.3 * v).max(bw);
                    let t = i as f32 / (n - 1).max(1) as f32;
                    let a = (60.0 + 195.0 * t * t).round() as u8;
                    p.layer.fill_rrect_solid((gr.0 + i as f32 * (bw + gap), gr.1 + gr.3 - bh, bw, bh), bw / 2.0, acc, if i + 1 == n { 255 } else { a });
                }
            }
        },
        None => {
            // no history: a thin track filled to the value
            if let Some(f) = panel.frac {
                let th = (h * 0.05).clamp(3.0, 8.0);
                let ty = gr.1 + (gr.3 - th) / 2.0;
                p.layer.fill_rrect_solid((gr.0, ty, gr.2, th), th / 2.0, ink, 28);
                p.layer.fill_rrect_solid((gr.0, ty, (gr.2 * f).max(th), th), th / 2.0, acc, 255);
            }
        }
    }
}

// ------------------------------------------------------------------ pillars

pub(super) fn draw_pillars(p: &mut Painter, c: &Ctx, panels: &[Panel], area: R) {
    if panels.is_empty() {
        return;
    }
    frame(p, c, area);
    let (line, _, hair_a) = line_style(c.s);
    let rects = cells(area, &weights(panels));
    for (i, (panel, rect)) in panels.iter().zip(rects.iter()).enumerate() {
        if i > 0 {
            if is_portrait(area) {
                hair(p, rect.0 + rect.2 * 0.06, rect.1, rect.2 * 0.88, line, hair_a);
            } else {
                vhair(p, rect.0, rect.1 + rect.3 * 0.08, rect.3 * 0.84, line, hair_a);
            }
        }
        pillar(p, c, panel, i, *rect);
    }
}

fn pillar(p: &mut Painter, c: &Ctx, panel: &Panel, idx: usize, (x, y, w, h): R) {
    if w < 60.0 || h < 50.0 {
        return;
    }
    let Some(frac) = panel.frac.filter(|_| !is_textual(panel)) else {
        text_panel(p, c, panel, idx, (x, y, w, h));
        return;
    };
    let ink = c.text;
    let acc = accent(c.s, idx);
    let pad = (w.min(h) * 0.08).clamp(9.0, 26.0);
    let inner_w = w - 2.0 * pad;
    let lcap = (h * 0.06).clamp(8.0, 16.0);
    let wide = w > h * 1.25;
    let thick_pct = c.s.pillars_width as f32 / 100.0;
    let fs = tiles::flow_secs(c.s.flow);
    let fill = |p: &mut Painter, rect: R, radius: f32| {
        p.layer.fill_rrect(rect, radius, &move |t| lerp_rgb(acc, (255, 255, 255), if fs > 0.0 { tiles::flow_t(t, fs) * 0.6 } else { t * 0.35 }), 255);
    };
    let stats: Vec<&Stat> = panel.stats.iter().take(3).collect();
    if !wide {
        // the capsule stands on the left, the text beside it
        let cw = (inner_w * thick_pct).clamp(14.0, inner_w * 0.5);
        let (cx, cy, ch) = (x + pad, y + pad, h - 2.0 * pad);
        p.layer.fill_rrect_solid((cx, cy, cw, ch), cw / 2.0, ink, 24);
        let fh = (ch * frac).max(cw);
        fill(p, (cx, cy + ch - fh, cw, fh), cw / 2.0);
        if c.s.pillars_ticks {
            for i in 0..=4 {
                let ty = cy + ch - (ch - cw) * i as f32 / 4.0 - cw / 2.0;
                let long = i % 2 == 0;
                hair(p, cx + cw + 5.0, ty, if long { 10.0 } else { 5.0 }, ink, if long { 120 } else { 70 });
            }
        }
        let tx = cx + cw + pad * if c.s.pillars_ticks { 2.0 } else { 1.0 };
        let tw_ = x + w - pad - tx;
        if tw_ < 30.0 {
            return;
        }
        p.text(tx, y + pad + lcap, &clip(p, &panel.title, lcap, tw_, W::Medium), lcap, W::Medium, ink, 185);
        let cap = fit_vu(p, &panel.hero, &panel.unit, h * 0.24, tw_, tw(p));
        let hero_base = y + pad + lcap + pad * 0.5 + cap * 1.1;
        value_unit(p, tx, hero_base, &panel.hero, &panel.unit, cap, tw(p), ink, 255, 150);
        let mut ty = hero_base + pad * 0.5;
        if !panel.sub.is_empty() {
            let sc = lcap * 0.95;
            p.text(tx, ty + sc * 1.2, &clip(p, &panel.sub, sc, tw_, W::Regular), sc, W::Regular, ink, 130);
            ty += sc * 1.9;
        }
        let stats_h = stats.len() as f32 * lcap * 3.0;
        if c.s.pillars_graph {
            if let Some((data, span)) = graph_data(c, panel) {
                let gh = (y + h - pad - stats_h - ty - pad * 0.4).min(h * 0.22);
                if gh > 14.0 {
                    p.layer.spark((tx, ty, tw_, gh), &data, span, acc, (h * 0.005).clamp(1.3, 2.4), 60, 255, true);
                    ty += gh + pad * 0.4;
                }
            }
        }
        let vcap = (lcap * 1.5).clamp(9.0, 22.0);
        let mut sy = (y + h - pad - stats_h).max(ty);
        for st in &stats {
            if sy + vcap * 2.0 > y + h - pad * 0.3 {
                break;
            }
            stat_cell(p, c, tx, sy, tw_, st, vcap, ink, 140);
            sy += lcap * 3.0;
        }
        return;
    }
    // a wide cell (a portrait panel): the text above, a horizontal capsule below
    let ph = (h * 0.12 * thick_pct / 0.24).clamp(8.0, h * 0.3);
    let (px, py) = (x + pad, y + h - pad - ph);
    p.text(x + pad, y + pad + lcap, &clip(p, &panel.title, lcap, inner_w * 0.5, W::Medium), lcap, W::Medium, ink, 185);
    let cap = fit_vu(p, &panel.hero, &panel.unit, (py - y - pad - lcap) * 0.7, inner_w * 0.5, tw(p));
    value_unit(p, x + pad, y + pad + lcap + pad * 0.4 + cap * 1.1, &panel.hero, &panel.unit, cap, tw(p), ink, 255, 150);
    let n = stats.len().min(2);
    let sw = inner_w * 0.22;
    let vcap = (lcap * 1.5).clamp(9.0, 22.0);
    for (i, st) in stats.iter().take(n).enumerate() {
        stat_cell(p, c, x + w - pad - (n - i) as f32 * (sw + pad * 0.5), y + pad, sw, st, vcap, ink, 140);
    }
    p.layer.fill_rrect_solid((px, py, inner_w, ph), ph / 2.0, ink, 24);
    fill(p, (px, py, (inner_w * frac).max(ph), ph), ph / 2.0);
    if c.s.pillars_ticks {
        for i in 0..=4 {
            let tx = px + (inner_w - ph) * i as f32 / 4.0 + ph / 2.0;
            let long = i % 2 == 0;
            vhair(p, tx, py - if long { 10.0 } else { 5.0 } - 3.0, if long { 10.0 } else { 5.0 }, ink, if long { 120 } else { 70 });
        }
    }
}
