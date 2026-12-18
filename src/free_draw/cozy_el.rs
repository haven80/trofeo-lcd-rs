//! The `cozy` element of a free layout (3.10.0): a fire, falling snow or a string of lights.
//!
//! Everything is drawn from a few soft shapes (stadiums and discs) with the same blending as
//! the rectangles, so a frame costs well under a millisecond. When an object may not move (the
//! `cozy_*` switches, or `anim=false`) it is drawn once in a pleasant fixed pose.

use super::*;
use trofeo_lcd::free::CozyObject;

type Area = (u32, u32, u32, u32);

/// A soft disc or ellipse centred on `(cx, cy)`.
fn blob(fb: &mut Framebuffer, area: Area, cx: f32, cy: f32, dw: f32, dh: f32, c: Rgb, a: f32) {
    if dw < 1.0 || dh < 1.0 || a <= 0.0 {
        return;
    }
    blend_round_rect(fb, area, cx - dw / 2.0, cy - dh / 2.0, dw, dh, dw.min(dh) / 2.0, c, a.min(1.0));
}

/// A number 0..1 that is always the same for the same `(i, salt)`.
fn hash01(i: u32, salt: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0xFFFF) as f32 / 65535.0
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

pub(super) fn draw_cozy(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), wd: &layouts::WidgetData) {
    let cozy = &opts().cozy;
    let moving = e.anim && cozy.moves(e.object);
    let t = if moving { anim_secs() as f32 } else { 0.0 };
    match e.object {
        CozyObject::Fire => {
            let load = if e.react && cozy.reactive { (wd.cpu_pct / 100.0).clamp(0.0, 1.0) } else { 0.5 };
            fire(fb, area, e, rect, t, moving, load)
        }
        CozyObject::Snow => snow(fb, area, e, rect, t),
        CozyObject::Lights => lights(fb, area, e, rect, t, moving),
        CozyObject::Train => train(fb, area, e, rect, t, moving),
        CozyObject::Smoke => smoke(fb, area, e, rect, t),
        CozyObject::Fireflies => fireflies(fb, area, e, rect, t, moving),
        CozyObject::Traffic => traffic(fb, area, e, rect, t, moving),
        CozyObject::Waves => waves(fb, area, e, rect, t, moving),
        CozyObject::Aurora => aurora(fb, area, e, rect, t, moving),
        CozyObject::Bubbles => bubbles(fb, area, e, rect, t, moving),
        CozyObject::Fish => fish(fb, area, e, rect, t, moving),
        CozyObject::Pine => pine(fb, area, e, rect),
        CozyObject::Tree => tree(fb, area, e, rect),
        CozyObject::House => house(fb, area, e, rect),
        CozyObject::Mountain => mountain(fb, area, e, rect),
        CozyObject::Cloud => cloud(fb, area, e, rect),
        CozyObject::Lamp => lamp(fb, area, e, rect),
        CozyObject::Moon => moon(fb, area, e, rect),
        CozyObject::Sun => sun(fb, area, e, rect),
    }
}

/// Flames from the bottom of the rectangle: five teardrops of three colours, logs and embers.
fn fire(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32, moving: bool, load: f32) {
    let (x, y, w, h) = rect;
    let outer = e.color.unwrap_or((0xFF, 0x5A, 0x14));
    let mid = e.color2.unwrap_or((0xFF, 0xA8, 0x2A));
    let core = (0xFF, 0xE8, 0x8A);
    let k = 0.62 + 0.38 * load;
    let base = y + h - h * 0.1;
    let cx = x + w / 2.0;
    // the warm glow around the fire
    blob(fb, area, cx, base - h * 0.35, w * 1.5, h * 1.1, outer, 0.10);
    blob(fb, area, cx, base - h * 0.3, w * 1.1, h * 0.8, mid, 0.10);
    // logs
    let log = (0x5A, 0x34, 0x1E);
    blend_round_rect(fb, area, x + w * 0.1, base - h * 0.03, w * 0.8, h * 0.12, h * 0.06, log, 1.0);
    blend_round_rect(fb, area, x + w * 0.2, base - h * 0.1, w * 0.6, h * 0.1, h * 0.05, mix(log, (0, 0, 0), 0.25), 1.0);
    // the flames
    let n = 5u32;
    for i in 0..n {
        let xi = (i as f32 + 0.5) / n as f32;
        let tall = 1.0 - 0.45 * (2.0 * xi - 1.0).abs();
        let ph = hash01(i, 7) * 6.28;
        let flick = if moving { 0.86 + 0.10 * (t * 7.0 + ph).sin() + 0.06 * (t * 13.0 + ph * 2.0).sin() } else { 0.95 };
        let sway = if moving { (t * 2.6 + ph).sin() * w * 0.025 } else { 0.0 };
        let fh = h * 0.78 * tall * k * flick;
        let fw = w * 0.34;
        let fx = x + w * (0.12 + 0.76 * xi) + sway;
        for (c, wf, hf) in [(outer, 1.0, 1.0), (mid, 0.7, 0.72), (core, 0.4, 0.42)] {
            teardrop(fb, area, fx, base - h * 0.06, fw * wf, fh * hf, c);
        }
    }
    // embers and sparks
    for i in 0..4u32 {
        let ph = hash01(i, 21);
        let rise = if moving { (t * 0.35 + ph).fract() } else { ph };
        let sx = cx + (hash01(i, 5) - 0.5) * w * 0.6 + if moving { (t * 2.0 + ph * 9.0).sin() * w * 0.03 } else { 0.0 };
        let sy = base - h * (0.3 + 0.7 * rise);
        blob(fb, area, sx, sy, w * 0.028, w * 0.028, mid, 0.9 * (1.0 - rise));
    }
}

/// A teardrop: a wide round bottom narrowing to a soft tip, standing on `base`.
fn teardrop(fb: &mut Framebuffer, area: Area, cx: f32, base: f32, w: f32, h: f32, c: Rgb) {
    blob(fb, area, cx, base - h * 0.2, w, h * 0.42, c, 1.0);
    blob(fb, area, cx, base - h * 0.45, w * 0.68, h * 0.5, c, 1.0);
    blob(fb, area, cx, base - h * 0.76, w * 0.36, h * 0.46, c, 1.0);
}

/// Flakes falling through the rectangle, each at its own speed and size.
fn snow(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32) {
    let (x, y, w, h) = rect;
    let c = e.color.unwrap_or((0xFF, 0xFF, 0xFF));
    let n = if e.count > 0 { e.count } else { ((w * h) / 9000.0).clamp(10.0, 80.0) as u32 };
    let unit = (w.min(h) / 150.0).max(1.0);
    for i in 0..n {
        let speed = 0.05 + 0.09 * hash01(i, 3);
        let fy = (hash01(i, 1) + t * speed).fract();
        let sway = (t * 0.8 + hash01(i, 4) * 6.28).sin() * w * 0.012;
        let fx = hash01(i, 2) * w + sway;
        let d = (1.6 + 2.6 * hash01(i, 5)) * unit;
        let a = 0.45 + 0.5 * hash01(i, 6);
        // flakes stay inside the rectangle
        if fx < 0.0 || fx > w {
            continue;
        }
        blob(fb, area, x + fx, y + fy * h, d, d, c, a);
    }
}

/// A string of bulbs hanging in a gentle curve across the rectangle, twinkling.
fn lights(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32, moving: bool) {
    let (x, y, w, h) = rect;
    let n = if e.count > 0 { e.count } else { (w / (h.max(8.0) * 1.1)).round().clamp(4.0, 60.0) as u32 };
    let cols = [(0xE6, 0x39, 0x46), (0xFF, 0xD1, 0x66), (0x2F, 0xB3, 0x5F), (0x4C, 0xC9, 0xF0)];
    let wire = (0x0E, 0x2B, 0x1E);
    let bulb = (h * 0.42).max(4.0);
    let sag = |u: f32| (u * std::f32::consts::PI).sin() * h * 0.45;
    // the wire, in short dashes along the curve
    let steps = (w / 6.0).max(8.0) as u32;
    for s in 0..steps {
        let u = s as f32 / steps as f32;
        blob(fb, area, x + u * w, y + bulb * 0.5 + sag(u), 3.0, 3.0, wire, 1.0);
    }
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        let b = if moving { 0.72 + 0.28 * (t * 2.2 + i as f32 * 1.7).sin() } else { 1.0 };
        let c = cols[i as usize % cols.len()];
        let (bx, by) = (x + u * w, y + bulb * 0.5 + sag(u) + bulb * 0.55);
        blob(fb, area, bx, by, bulb * 2.0, bulb * 2.0, c, 0.16 * b);
        blob(fb, area, bx, by, bulb, bulb, mix((0x20, 0x20, 0x20), c, b), 1.0);
        blob(fb, area, bx - bulb * 0.15, by - bulb * 0.2, bulb * 0.28, bulb * 0.28, (0xFF, 0xFF, 0xFF), 0.7 * b);
    }
}

/// Puffs of smoke rising from the bottom of the rectangle: they grow, drift and fade.
fn smoke(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32) {
    let (x, y, w, h) = rect;
    let c = e.color.unwrap_or((0xD8, 0xDA, 0xE4));
    let n = if e.count > 0 { e.count } else { 5 };
    for i in 0..n {
        let u = (t * 0.11 + i as f32 / n as f32).fract();
        let drift = (u * 5.0 + hash01(i, 8) * 6.28).sin() * w * 0.18 * u;
        let d = w * (0.35 + 0.65 * u);
        blob(fb, area, x + w / 2.0 + drift + u * w * 0.25, y + h - u * h, d, d * 0.9, c, 0.5 * (1.0 - u) * (1.0 - u * 0.3));
    }
}

/// A small steam train (and its cars) running left to right along the bottom of the rectangle,
/// and starting again at the left. Still, it stands a third of the way along.
fn train(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32, moving: bool) {
    let (x, y, w, h) = rect;
    let cars = if e.count > 0 { e.count.min(8) } else { 3 };
    let u = h * 0.9; // unit: the height of the locomotive's body
    let (loco_w, car_w, gap) = (u * 1.7, u * 1.35, u * 0.12);
    let len = loco_w + cars as f32 * (car_w + gap);
    let travel = w + len;
    let pos = if moving { (travel * 0.45 + t * w * 0.045).rem_euclid(travel) } else { travel * 0.45 };
    // the train points to the right: the locomotive is at the front (the right-hand end)
    let front = x - len + pos + len; // right edge of the locomotive
    let base = y + h;
    let wheel = u * 0.3;
    let colors = [(0x2F, 0x9E, 0x5B), (0x3A, 0x7B, 0xD5), (0xF2, 0xB1, 0x34), (0xB0, 0x4B, 0xC9), (0xE6, 0x39, 0x46), (0x4C, 0xC9, 0xF0), (0x2F, 0x9E, 0x5B), (0x3A, 0x7B, 0xD5)];
    let ink = (0x1E, 0x1A, 0x1A);
    let clip = |px: f32, pw: f32| px + pw > x && px < x + w;
    // the locomotive
    let lx = front - loco_w;
    if clip(lx, loco_w) {
        let red = e.color.unwrap_or((0xD6, 0x28, 0x39));
        blend_round_rect(fb, area, lx + loco_w * 0.3, base - wheel * 1.2 - u * 0.7, loco_w * 0.7, u * 0.7, u * 0.18, red, 1.0); // boiler
        blend_round_rect(fb, area, lx, base - wheel * 1.2 - u * 1.0, loco_w * 0.34, u * 1.0, u * 0.1, mix(red, (0, 0, 0), 0.25), 1.0); // cabin
        blend_round_rect(fb, area, lx - 2.0, base - wheel * 1.2 - u * 1.07, loco_w * 0.38, u * 0.1, u * 0.04, ink, 1.0); // cabin roof
        blend_round_rect(fb, area, lx + loco_w * 0.78, base - wheel * 1.2 - u * 1.0, u * 0.2, u * 0.34, u * 0.05, ink, 1.0); // chimney
        blend_round_rect(fb, area, lx + loco_w - u * 0.08, base - wheel * 1.2 - u * 0.5, u * 0.1, u * 0.22, u * 0.04, (0xFF, 0xE0, 0x7A), 1.0); // lamp
        blend_round_rect(fb, area, lx + loco_w * 0.06, base - wheel * 1.2 - u * 0.78, loco_w * 0.2, u * 0.3, u * 0.05, (0xFF, 0xC8, 0x57), 1.0); // window
        for k in 0..3 {
            let wx = lx + loco_w * (0.2 + 0.28 * k as f32);
            blob(fb, area, wx, base - wheel * 0.6, wheel * 1.2, wheel * 1.2, ink, 1.0);
            blob(fb, area, wx, base - wheel * 0.6, wheel * 0.5, wheel * 0.5, (0xC8, 0xA2, 0x5A), 1.0);
        }
    }
    // the cars
    for i in 0..cars {
        let cx0 = lx - (i as f32 + 1.0) * (car_w + gap);
        if !clip(cx0, car_w) {
            continue;
        }
        let col = colors[i as usize % colors.len()];
        blend_round_rect(fb, area, cx0, base - wheel * 1.2 - u * 0.62, car_w, u * 0.62, u * 0.08, col, 1.0);
        blend_round_rect(fb, area, cx0 + car_w * 0.08, base - wheel * 1.2 - u * 0.62 - u * 0.2, car_w * 0.3, u * 0.22, u * 0.05, (0xE6, 0x39, 0x46), 1.0); // gift
        blend_round_rect(fb, area, cx0 + car_w * 0.5, base - wheel * 1.2 - u * 0.62 - u * 0.3, car_w * 0.36, u * 0.32, u * 0.05, (0xFF, 0xD1, 0x66), 1.0); // gift
        for k in 0..2 {
            let wx = cx0 + car_w * (0.25 + 0.5 * k as f32);
            blob(fb, area, wx, base - wheel * 0.6, wheel * 1.2, wheel * 1.2, ink, 1.0);
        }
        blend_rect(fb, area, cx0 - gap, base - wheel * 1.2 - u * 0.1, gap + 1.0, 3.0, ink, 1.0); // coupling
    }
}

/// Fireflies: small warm dots that drift slowly inside the rectangle and glow on and off.
/// Still, they hang in place at a steady glow.
fn fireflies(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32, moving: bool) {
    let (x, y, w, h) = rect;
    let c = e.color.unwrap_or((0xFF, 0xE0, 0x6B));
    let n = if e.count > 0 { e.count } else { ((w * h) / 22000.0).clamp(5.0, 30.0) as u32 };
    let unit = (w.min(h) / 160.0).max(1.0);
    for i in 0..n {
        let ph = hash01(i, 7) * 6.28;
        let (mut fx, mut fy) = (hash01(i, 1), hash01(i, 2));
        let mut a = 0.8;
        if moving {
            fx = (fx + 0.08 * (t * 0.22 + ph).sin() + 0.05 * (t * 0.37 + ph * 2.0).sin()).clamp(0.02, 0.98);
            fy = (fy + 0.07 * (t * 0.19 + ph * 3.0).cos()).clamp(0.02, 0.98);
            a = (0.5 + 0.5 * (t * (0.7 + hash01(i, 3)) + ph).sin()).powi(2);
        }
        let (px, py) = (x + fx * w, y + fy * h);
        blob(fb, area, px, py, 11.0 * unit, 11.0 * unit, c, 0.10 * a);
        blob(fb, area, px, py, 6.0 * unit, 6.0 * unit, c, 0.30 * a);
        blob(fb, area, px, py, 2.6 * unit, 2.6 * unit, mix(c, (0xFF, 0xFF, 0xFF), 0.5), 0.35 + 0.65 * a);
    }
}

/// Flying cars: small glowing capsules crossing the rectangle in a few lanes, some each way, at
/// different speeds. Still, they are frozen at a pleasant spread.
fn traffic(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32, moving: bool) {
    let (x, y, w, h) = rect;
    let n = if e.count > 0 { e.count } else { (w / 170.0).clamp(3.0, 12.0) as u32 };
    let lanes = 3u32;
    let u = (h / 4.0).clamp(3.0, 9.0);
    let palette: [Rgb; 4] = [(0x4C, 0xE0, 0xFF), (0xFF, 0x4F, 0xC8), (0xFF, 0xB3, 0x47), (0xE8, 0xF4, 0xFF)];
    let base = e.color.unwrap_or(palette[0]);
    for i in 0..n {
        let lane = i % lanes;
        let right = (lane + i / lanes) % 2 == 0;
        let speed = 0.025 + 0.05 * hash01(i, 11);
        let mut f = hash01(i, 12);
        if moving {
            f = (f + t * speed).fract();
        }
        let fx = if right { f } else { 1.0 - f };
        let cy = y + h * (0.12 + 0.76 * lane as f32 / (lanes - 1) as f32);
        let cx = x + fx * w;
        let col = if e.color.is_some() { base } else { palette[(hash01(i, 13) * 4.0) as usize % 4] };
        let dir = if right { 1.0 } else { -1.0 };
        let len = u * (3.6 + 1.6 * hash01(i, 14));
        blob(fb, area, cx - dir * len * 0.8, cy, len * 1.9, u * 1.4, col, 0.14); // trail
        blob(fb, area, cx - dir * len * 0.3, cy, len, u * 1.2, mix(col, (0x10, 0x14, 0x30), 0.55), 1.0); // body
        blob(fb, area, cx - dir * len * 0.3, cy - u * 0.1, len * 0.7, u * 0.35, col, 0.9); // light strip
        blob(fb, area, cx + dir * len * 0.2, cy, u * 2.2, u * 2.2, col, 0.25); // headlight glow
        blob(fb, area, cx + dir * len * 0.2, cy, u * 0.9, u * 0.9, (0xFF, 0xFF, 0xFF), 0.95);
    }
}

/// Sea ripples: rows of short soft dashes that slide sideways, the near rows longer and faster
/// than the far ones, alternate rows going opposite ways. Still, the same rows stand in place.
fn waves(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32, moving: bool) {
    let (x, y, w, h) = rect;
    let c = e.color.unwrap_or((0xC4, 0xE6, 0xFF));
    let rows = if e.count > 0 { e.count.min(24) } else { (h / 24.0).clamp(3.0, 10.0) as u32 };
    for r in 0..rows {
        let s = 0.35 + 0.65 * (r as f32 + 0.5) / rows as f32; // 0 far .. 1 near
        let ry = y + h * (r as f32 + 0.5) / rows as f32;
        let len = 26.0 + 70.0 * s;
        let thick = 2.0 + 2.6 * s;
        let gap = len * 2.3;
        let dir = if r % 2 == 0 { 1.0 } else { -1.0 };
        let off = hash01(r, 21) * gap + if moving { dir * t * (5.0 + 14.0 * s) } else { 0.0 };
        let n = (w / gap) as i32 + 2;
        for k in -1..n {
            let jitter = hash01(r * 64 + (k + 1) as u32, 22);
            let px = x + (k as f32 * gap + off).rem_euclid(w + gap) - gap * 0.5 + jitter * gap * 0.3;
            let bob = if moving { (t * 0.9 + jitter * 6.28).sin() * thick * 0.5 } else { 0.0 };
            let l = len * (0.6 + 0.6 * jitter);
            if px + l < x || px > x + w {
                continue;
            }
            blend_round_rect(fb, area, px, ry + bob, l, thick, thick / 2.0, c, 0.10 + 0.16 * s);
        }
    }
}

/// Northern lights: soft vertical curtains across the rectangle, green fading to violet from one
/// side to the other, each one slowly swaying and changing height; every curtain is a few
/// translucent layers of different heights around its middle, so it glows and fades at both ends.
/// Still, a fixed gentle wave.
fn aurora(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32, moving: bool) {
    let (x, y, w, h) = rect;
    let green = e.color.unwrap_or((0x4C, 0xFF, 0xB0));
    let violet = e.color2.unwrap_or((0x9B, 0x6B, 0xFF));
    let n = if e.count > 0 { e.count.min(80) } else { (w / 26.0).clamp(10.0, 50.0) as u32 };
    let cw = w / n as f32;
    let tt = if moving { t } else { 0.0 };
    for i in 0..n {
        let f = i as f32 / n as f32;
        let wave = (f * 7.0 + tt * 0.25).sin();
        let top_frac = 0.55 + 0.3 * (0.5 + 0.5 * (f * 4.0 - tt * 0.18 + 1.3).sin());
        let col_h = h * top_frac * (0.85 + 0.15 * wave);
        let mid = y + h * (0.5 + 0.1 * (f * 5.0 + tt * 0.2).sin());
        let cx = x + (i as f32 + 0.5) * cw + wave * cw * 0.4;
        let col = mix(green, violet, (f * 1.3 - 0.15).clamp(0.0, 1.0));
        for (k, frac) in [1.0f32, 0.72, 0.46, 0.22].iter().enumerate() {
            let ch = col_h * frac;
            let a = 0.07 + 0.015 * k as f32;
            blend_round_rect(fb, area, cx - cw * 0.9, mid - ch / 2.0, cw * 1.8, ch, cw * 0.9, col, a);
        }
    }
}

/// Bubbles rising through the rectangle, swaying a little, each at its own speed and size.
/// Still, they hang at fixed places.
fn bubbles(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32, moving: bool) {
    let (x, y, w, h) = rect;
    let c = e.color.unwrap_or((0xD8, 0xF4, 0xFF));
    let n = if e.count > 0 { e.count } else { ((w * h) / 14000.0).clamp(6.0, 40.0) as u32 };
    let unit = (w.min(h) / 150.0).max(1.0);
    for i in 0..n {
        let speed = 0.04 + 0.07 * hash01(i, 31);
        let mut f = hash01(i, 32);
        let mut sway = 0.0;
        if moving {
            f = (f + t * speed).fract();
            sway = (t * 0.9 + hash01(i, 33) * 6.28).sin() * w * 0.01;
        }
        let px = x + hash01(i, 34) * w + sway;
        let py = y + (1.0 - f) * h;
        let d = (3.0 + 9.0 * hash01(i, 35)) * unit;
        blob(fb, area, px, py, d, d, c, 0.10);
        blob(fb, area, px, py, d * 0.82, d * 0.82, c, 0.12);
        blob(fb, area, px - d * 0.2, py - d * 0.22, d * 0.22, d * 0.22, (0xFF, 0xFF, 0xFF), 0.75);
    }
}

/// Fish swimming across the rectangle, some each way, with a little up-and-down; a body, a tail,
/// a light stripe and an eye. Still, they stand at fixed places.
fn fish(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), t: f32, moving: bool) {
    let (x, y, w, h) = rect;
    let n = if e.count > 0 { e.count } else { (w / 260.0).clamp(3.0, 10.0) as u32 };
    let unit = (h / 300.0).clamp(0.8, 2.0);
    let palette: [Rgb; 4] = [(0xFF, 0x9A, 0x3C), (0xFF, 0xD2, 0x3F), (0x4C, 0xC9, 0xF0), (0xFF, 0x6F, 0xB5)];
    for i in 0..n {
        let right = i % 2 == 0;
        let speed = 0.02 + 0.035 * hash01(i, 41);
        let mut f = hash01(i, 42);
        let mut wig = 0.0;
        if moving {
            f = (f + t * speed).fract();
            wig = (t * 1.3 + hash01(i, 43) * 6.28).sin() * h * 0.012;
        }
        let fx = if right { f } else { 1.0 - f };
        let cx = x + fx * w;
        let cy = y + h * (0.08 + 0.84 * hash01(i, 44)) + wig;
        let s = (9.0 + 9.0 * hash01(i, 45)) * unit;
        let col = e.color.unwrap_or(palette[(hash01(i, 46) * 4.0) as usize % 4]);
        let dir = if right { 1.0 } else { -1.0 };
        blob(fb, area, cx - dir * s * 1.35, cy, s * 0.9, s * 0.95, col, 0.95); // tail
        blob(fb, area, cx, cy, s * 2.3, s * 1.2, col, 1.0); // body
        blob(fb, area, cx, cy - s * 0.2, s * 1.7, s * 0.4, (0xFF, 0xFF, 0xFF), 0.30); // stripe
        blob(fb, area, cx + dir * s * 0.65, cy - s * 0.12, s * 0.34, s * 0.34, (0xFF, 0xFF, 0xFF), 1.0);
        blob(fb, area, cx + dir * s * 0.7, cy - s * 0.12, s * 0.16, s * 0.16, (0x10, 0x14, 0x30), 1.0);
    }
}

// ---- still scenery -------------------------------------------------------------------------
// One element each, however many shapes it is made of: they cost nothing in the 200 elements of
// a layout, and they never move.

/// A pine of `count` tiers (0 = 4) with snow on each; `color` the needles, `color2` the snow.
fn pine(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32)) {
    let (x, y, w, h) = rect;
    let col = e.color.unwrap_or((0x14, 0x50, 0x2B));
    let snow = e.color2.unwrap_or((0xEA, 0xF1, 0xFA));
    let n = if e.count > 0 { e.count.min(8) } else { 4 };
    let cx = x + w / 2.0;
    blend_round_rect(fb, area, cx - w * 0.05, y + h * 0.86, w * 0.1, h * 0.14, w * 0.03, (0x4B, 0x2E, 0x1C), 1.0);
    let th = h * 0.84 / n as f32 * 1.55;
    for k in 0..n {
        let f = (k + 1) as f32 / n as f32;
        let tw = w * (0.4 + 0.6 * f);
        let ty = y + h * 0.04 + (h * 0.84 - th) * k as f32 / (n.max(2) - 1) as f32;
        let c = if k % 2 == 0 { col } else { mix(col, (0x2A, 0x8A, 0x4C), 0.5) };
        blend_round_rect(fb, area, cx - tw / 2.0, ty, tw, th, th * 0.4, c, 1.0);
        blend_round_rect(fb, area, cx - tw * 0.36, ty, tw * 0.72, th * 0.2, th * 0.1, snow, 0.9);
    }
}

/// A round leafy tree; `color` the leaves, `color2` the lighter top.
fn tree(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32)) {
    let (x, y, w, h) = rect;
    let dark = e.color.unwrap_or((0x1E, 0x6B, 0x3A));
    let light = e.color2.unwrap_or_else(|| mix(dark, (0x6C, 0xC0, 0x6A), 0.45));
    let cx = x + w / 2.0;
    blend_round_rect(fb, area, cx - w * 0.07, y + h * 0.5, w * 0.14, h * 0.5, w * 0.04, (0x5A, 0x3A, 0x24), 1.0);
    blob(fb, area, cx - w * 0.24, y + h * 0.5, w * 0.6, h * 0.42, dark, 1.0);
    blob(fb, area, cx + w * 0.24, y + h * 0.5, w * 0.6, h * 0.42, dark, 1.0);
    blob(fb, area, cx, y + h * 0.34, w * 0.9, h * 0.62, dark, 1.0);
    blob(fb, area, cx - w * 0.1, y + h * 0.26, w * 0.55, h * 0.38, light, 0.9);
    blob(fb, area, cx + w * 0.16, y + h * 0.34, w * 0.34, h * 0.24, light, 0.7);
}

/// A little house: walls, a roof of four layers, a chimney, lit windows and a door.
/// `color` the walls, `color2` the roof, `count` the windows (0 = 2).
fn house(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32)) {
    let (x, y, w, h) = rect;
    let wall = e.color.unwrap_or((0x8A, 0x5A, 0x36));
    let roof = e.color2.unwrap_or((0x7A, 0x2E, 0x2E));
    let n = if e.count > 0 { e.count.min(6) } else { 2 };
    let body_y = y + h * 0.42;
    let body_h = h * 0.58;
    blend_round_rect(fb, area, x, body_y, w, body_h, w * 0.012, wall, 1.0);
    let slots = n + 1;
    let door = slots / 2;
    let sw = w / slots as f32;
    for s in 0..slots {
        let cx = x + sw * (s as f32 + 0.5);
        if s == door {
            blend_round_rect(fb, area, cx - sw * 0.2, body_y + body_h * 0.42, sw * 0.4, body_h * 0.58, sw * 0.18, (0x3A, 0x24, 0x15), 1.0);
        } else {
            blob(fb, area, cx, body_y + body_h * 0.36, sw * 1.1, sw * 1.1, (0xFF, 0xB3, 0x47), 0.12);
            blend_round_rect(fb, area, cx - sw * 0.22, body_y + body_h * 0.16, sw * 0.44, body_h * 0.4, sw * 0.06, (0xFF, 0xC8, 0x57), 1.0);
            blend_rect(fb, area, cx - 0.5, body_y + body_h * 0.16, 1.5, body_h * 0.4, (0x7A, 0x4B, 0x2B), 1.0);
        }
    }
    for k in 0..4 {
        let rw = w * (0.5 + 0.2 * k as f32);
        let ry = y + h * 0.04 + k as f32 * h * 0.1;
        let c = if k < 1 { (0xEA, 0xF1, 0xFA) } else { roof };
        blend_round_rect(fb, area, x + w / 2.0 - rw / 2.0, ry, rw, h * 0.12, h * 0.04, c, 1.0);
    }
    blend_round_rect(fb, area, x + w * 0.66, y + h * 0.05, w * 0.07, h * 0.2, w * 0.008, (0x7A, 0x4B, 0x42), 1.0); // chimney
    blend_round_rect(fb, area, x + w * 0.65, y + h * 0.03, w * 0.09, h * 0.05, w * 0.01, (0xEA, 0xF1, 0xFA), 1.0);
}

/// A snowy mountain of stacked layers; `color` the rock, `color2` the snow, `count` the layers (0 = 14).
fn mountain(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32)) {
    let (x, y, w, h) = rect;
    let rock = e.color.unwrap_or((0x22, 0x36, 0x60));
    let snow = e.color2.unwrap_or((0xE8, 0xF1, 0xFF));
    let n = if e.count > 0 { e.count.clamp(3, 40) } else { 14 };
    let cx = x + w / 2.0;
    for k in 0..n {
        let f = (k + 1) as f32 / n as f32;
        let sw = w * f;
        let c = if (k as f32) < n as f32 * 0.35 { snow } else { rock };
        blend_round_rect(fb, area, cx - sw / 2.0, y + h * k as f32 / n as f32, sw, h / n as f32 + 1.5, 2.0, c, 1.0);
    }
}

/// A soft flat-bottomed cloud; `color` its colour.
fn cloud(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32)) {
    let (x, y, w, h) = rect;
    let c = e.color.unwrap_or((0xF4, 0xF8, 0xFF));
    blend_round_rect(fb, area, x, y + h * 0.5, w, h * 0.5, h * 0.25, c, 0.92);
    blob(fb, area, x + w * 0.3, y + h * 0.5, w * 0.34, h * 0.75, c, 0.92);
    blob(fb, area, x + w * 0.55, y + h * 0.38, w * 0.4, h * 0.9, c, 0.92);
    blob(fb, area, x + w * 0.78, y + h * 0.56, w * 0.28, h * 0.6, c, 0.92);
}

/// A lamp post with a glowing lantern; `color` the glow.
fn lamp(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32)) {
    let (x, y, w, h) = rect;
    let glow = e.color.unwrap_or((0xFF, 0xC8, 0x57));
    let cx = x + w / 2.0;
    let head = (w * 0.9).min(h * 0.18).max(4.0);
    for (k, a) in [(4.4f32, 0.04f32), (3.2, 0.06), (2.2, 0.09)] {
        blob(fb, area, cx, y + head * 0.7, head * k, head * k, glow, a);
    }
    blend_round_rect(fb, area, cx - w * 0.07, y + head * 1.3, w * 0.14, h - head * 1.3, w * 0.04, (0x2A, 0x24, 0x2A), 1.0);
    blend_round_rect(fb, area, cx - w * 0.3, y + h - h * 0.03, w * 0.6, h * 0.03, 2.0, (0x2A, 0x24, 0x2A), 1.0);
    blend_round_rect(fb, area, cx - head * 0.5, y + head * 0.2, head, head * 1.1, head * 0.2, (0x2A, 0x24, 0x2A), 1.0);
    blend_round_rect(fb, area, cx - head * 0.38, y + head * 0.32, head * 0.76, head * 0.86, head * 0.16, mix(glow, (0xFF, 0xFF, 0xFF), 0.3), 1.0);
}

/// A crescent moon with a halo; `color` the moon, `color2` the sky behind it (it hides the bite).
fn moon(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32)) {
    let (x, y, w, h) = rect;
    let d = w.min(h) * 0.45;
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let c = e.color.unwrap_or((0xF3, 0xF8, 0xFF));
    let sky = e.color2.unwrap_or((0x0E, 0x1B, 0x40));
    for (k, a) in [(2.6f32, 0.05f32), (2.0, 0.07), (1.5, 0.09)] {
        blob(fb, area, cx, cy, d * k, d * k, (0xCF, 0xE3, 0xFF), a);
    }
    blob(fb, area, cx, cy, d, d, c, 1.0);
    blob(fb, area, cx + d * 0.16, cy - d * 0.08, d * 0.86, d * 0.86, sky, 1.0);
}

/// A sun with a halo; `color` its colour.
fn sun(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32)) {
    let (x, y, w, h) = rect;
    let d = w.min(h) * 0.45;
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let c = e.color.unwrap_or((0xFF, 0xD2, 0x3F));
    for (k, a) in [(3.0f32, 0.04f32), (2.3, 0.06), (1.7, 0.09), (1.3, 0.14)] {
        blob(fb, area, cx, cy, d * k, d * k, c, a);
    }
    blob(fb, area, cx, cy, d, d, c, 1.0);
    blob(fb, area, cx, cy, d * 0.72, d * 0.72, mix(c, (0xFF, 0xFF, 0xFF), 0.55), 1.0);
}
