//! Modern weather icons, drawn from shapes (a sun with rays, soft clouds, rain drops, snow
//! flakes, a lightning bolt) instead of the 8x8 bitmaps of `weather_icon`.
//!
//! An icon is drawn once for a condition and a size, with smooth edges (4x4 samples a pixel),
//! and the picture is kept by the caller: drawing a screen afterwards is a copy of a small
//! picture, so it costs next to nothing in CPU, and a few KB of memory for each icon in use.

use crate::weather_icon::WeatherIcon;

type Rgb = (u8, u8, u8);

/// Samples along each side of a pixel (16 a pixel).
const SS: usize = 4;

#[derive(Clone)]
enum Shape {
    Circle(f32, f32, f32),
    /// A line from a to b with round ends of radius r.
    Capsule(f32, f32, f32, f32, f32),
    /// x0, y0, x1, y1, corner radius.
    RoundBox(f32, f32, f32, f32, f32),
    Poly(Vec<(f32, f32)>),
    Union(Vec<Shape>),
}

impl Shape {
    fn contains(&self, x: f32, y: f32) -> bool {
        match self {
            Shape::Circle(cx, cy, r) => (x - cx).powi(2) + (y - cy).powi(2) <= r * r,
            Shape::Capsule(ax, ay, bx, by, r) => {
                let (dx, dy) = (bx - ax, by - ay);
                let len2 = dx * dx + dy * dy;
                let t = if len2 <= 0.0 { 0.0 } else { (((x - ax) * dx + (y - ay) * dy) / len2).clamp(0.0, 1.0) };
                let (px, py) = (ax + t * dx, ay + t * dy);
                (x - px).powi(2) + (y - py).powi(2) <= r * r
            }
            Shape::RoundBox(x0, y0, x1, y1, r) => {
                let r = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0);
                let cx = x.clamp(x0 + r, x1 - r);
                let cy = y.clamp(y0 + r, y1 - r);
                x >= *x0 && x <= *x1 && y >= *y0 && y <= *y1 && (x - cx).powi(2) + (y - cy).powi(2) <= r * r
            }
            Shape::Poly(pts) => {
                let mut inside = false;
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let (xi, yi) = pts[i];
                    let (xj, yj) = pts[j];
                    if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                        inside = !inside;
                    }
                    j = i;
                }
                inside
            }
            Shape::Union(v) => v.iter().any(|s| s.contains(x, y)),
        }
    }
}

/// One shape with its colour: from `top` at `y0` to `bottom` at `y1`.
struct Layer {
    shape: Shape,
    top: Rgb,
    bottom: Rgb,
    y0: f32,
    y1: f32,
}

fn layer(shape: Shape, top: Rgb, bottom: Rgb, y0: f32, y1: f32) -> Layer {
    Layer { shape, top, bottom, y0, y1 }
}

fn flat(shape: Shape, c: Rgb) -> Layer {
    layer(shape, c, c, 0.0, 1.0)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    (f(a.0, b.0), f(a.1, b.1), f(a.2, b.2))
}

/// A soft cloud: three round puffs on a rounded base. `(ox, oy)` is where its corner goes and
/// `s` how big it is (1 = the whole icon).
fn cloud_shape(ox: f32, oy: f32, s: f32) -> Shape {
    let p = |x: f32, y: f32| (ox + x * s, oy + y * s);
    let (c1x, c1y) = p(0.30, 0.60);
    let (c2x, c2y) = p(0.47, 0.46);
    let (c3x, c3y) = p(0.68, 0.57);
    let (b0x, b0y) = p(0.16, 0.57);
    let (b1x, b1y) = p(0.84, 0.78);
    Shape::Union(vec![
        Shape::Circle(c1x, c1y, 0.15 * s),
        Shape::Circle(c2x, c2y, 0.21 * s),
        Shape::Circle(c3x, c3y, 0.16 * s),
        Shape::RoundBox(b0x, b0y, b1x, b1y, 0.105 * s),
    ])
}

fn cloud_layer(ox: f32, oy: f32, s: f32, light: bool, shade: f32) -> Layer {
    // white clouds for a dark page, soft slate ones for a light page; `shade` darkens (storms)
    let (top, bottom) = if light { ((0xC9, 0xD4, 0xE6), (0x8D, 0x9D, 0xB6)) } else { ((0xF6, 0xF9, 0xFF), (0xB4, 0xC1, 0xD8)) };
    let dark = (0x4A, 0x55, 0x6B);
    layer(cloud_shape(ox, oy, s), mix(top, dark, shade), mix(bottom, dark, shade), oy + 0.3 * s, oy + 0.8 * s)
}

fn sun_layers(cx: f32, cy: f32, r: f32, rays: bool) -> Vec<Layer> {
    let mut out = Vec::new();
    if rays {
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::TAU / 8.0;
            let (sn, cs) = a.sin_cos();
            let (r0, r1) = (r * 1.38, r * 1.85);
            out.push(flat(Shape::Capsule(cx + cs * r0, cy + sn * r0, cx + cs * r1, cy + sn * r1, r * 0.17), (0xFF, 0xB8, 0x2E)));
        }
    }
    out.push(layer(Shape::Circle(cx, cy, r), (0xFF, 0xE0, 0x5C), (0xFF, 0x9F, 0x1C), cy - r, cy + r));
    out
}

fn drops(xs: &[f32], y0: f32, y1: f32, color: Rgb, r: f32) -> Vec<Layer> {
    xs.iter().map(|x| flat(Shape::Capsule(*x, y0, x - 0.045, y1, r), color)).collect()
}

fn flake(cx: f32, cy: f32, len: f32, color: Rgb) -> Vec<Layer> {
    (0..3)
        .map(|i| {
            let a = i as f32 * std::f32::consts::PI / 3.0;
            let (sn, cs) = a.sin_cos();
            flat(Shape::Capsule(cx - cs * len, cy - sn * len, cx + cs * len, cy + sn * len, 0.02), color)
        })
        .collect()
}

fn layers_for(icon: WeatherIcon, light: bool) -> Vec<Layer> {
    let blue = (0x4D, 0xA3, 0xFF);
    match icon {
        WeatherIcon::Clear => sun_layers(0.5, 0.5, 0.2, true),
        WeatherIcon::PartlyCloudy => {
            let mut v = sun_layers(0.36, 0.37, 0.15, true);
            v.push(cloud_layer(0.14, 0.24, 0.86, light, 0.0));
            v
        }
        WeatherIcon::Cloudy => vec![cloud_layer(0.0, 0.0, 0.8, light, 0.35), cloud_layer(0.10, 0.20, 0.88, light, 0.0)],
        WeatherIcon::Fog => {
            let mut v = vec![cloud_layer(0.08, -0.04, 0.84, light, 0.1)];
            let line = if light { (0x8D, 0x9D, 0xB6) } else { (0xB4, 0xC1, 0xD8) };
            for (y, x0, x1) in [(0.74, 0.22, 0.80), (0.84, 0.14, 0.72), (0.94, 0.26, 0.76)] {
                v.push(flat(Shape::Capsule(x0, y, x1, y, 0.03), line));
            }
            v
        }
        WeatherIcon::Drizzle => {
            let mut v = vec![cloud_layer(0.06, -0.08, 0.88, light, 0.15)];
            v.extend(drops(&[0.38, 0.54, 0.70], 0.76, 0.85, (0x8F, 0xC8, 0xFF), 0.024));
            v
        }
        WeatherIcon::Rain => {
            let mut v = vec![cloud_layer(0.06, -0.08, 0.88, light, 0.3)];
            v.extend(drops(&[0.36, 0.52, 0.68], 0.72, 0.92, blue, 0.03));
            v
        }
        WeatherIcon::Snow => {
            let mut v = vec![cloud_layer(0.06, -0.08, 0.88, light, 0.2)];
            let c = if light { (0x6F, 0xA8, 0xE8) } else { (0xD6, 0xEC, 0xFF) };
            v.extend(flake(0.34, 0.82, 0.065, c));
            v.extend(flake(0.54, 0.90, 0.065, c));
            v.extend(flake(0.72, 0.80, 0.065, c));
            v
        }
        WeatherIcon::Thunder => {
            let mut v = vec![cloud_layer(0.06, -0.08, 0.88, light, 0.55)];
            v.push(layer(
                Shape::Poly(vec![(0.56, 0.58), (0.36, 0.84), (0.49, 0.84), (0.41, 0.97), (0.67, 0.70), (0.53, 0.70), (0.62, 0.58)]),
                (0xFF, 0xE9, 0x4D),
                (0xFF, 0xA8, 0x1F),
                0.58,
                1.0,
            ));
            v
        }
    }
}

/// The icon as RGBA (straight alpha), `size` x `size` pixels. `light` is for a light page
/// (the clouds are darker). `mono` draws the whole icon in one colour.
pub fn render(icon: WeatherIcon, size: u32, light: bool, mono: Option<Rgb>) -> Vec<u8> {
    let size = size.clamp(8, 512) as usize;
    let layers = layers_for(icon, light);
    let mut out = vec![0u8; size * size * 4];
    let n = (SS * SS) as f32;
    for py in 0..size {
        for px in 0..size {
            let (mut r, mut g, mut b, mut cover) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = (px as f32 + (sx as f32 + 0.5) / SS as f32) / size as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) / SS as f32) / size as f32;
                    // the last layer that holds the sample is the one on top
                    if let Some(l) = layers.iter().rev().find(|l| l.shape.contains(x, y)) {
                        let c = match mono {
                            Some(c) => c,
                            None => mix(l.top, l.bottom, (y - l.y0) / (l.y1 - l.y0).max(0.001)),
                        };
                        r += c.0 as f32;
                        g += c.1 as f32;
                        b += c.2 as f32;
                        cover += 1.0;
                    }
                }
            }
            if cover > 0.0 {
                let i = (py * size + px) * 4;
                out[i] = (r / cover).round() as u8;
                out[i + 1] = (g / cover).round() as u8;
                out[i + 2] = (b / cover).round() as u8;
                out[i + 3] = (cover / n * 255.0).round() as u8;
            }
        }
    }
    out
}

/// The same picture as [`render`], drawn the first time and kept (a handful of icons at a few
/// sizes, a few KB each).
pub fn cached(icon: WeatherIcon, size: u32, light: bool, mono: Option<Rgb>) -> std::sync::Arc<Vec<u8>> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<(u8, u32, bool, Option<Rgb>), Arc<Vec<u8>>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = (icon as u8, size, light, mono);
    if let Some(p) = cache.lock().ok().and_then(|c| c.get(&key).cloned()) {
        return p;
    }
    let pic = Arc::new(render(icon, size, light, mono));
    if let Ok(mut c) = cache.lock() {
        if c.len() > 64 {
            c.clear();
        }
        c.insert(key, Arc::clone(&pic));
    }
    pic
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [WeatherIcon; 8] = [
        WeatherIcon::Clear,
        WeatherIcon::PartlyCloudy,
        WeatherIcon::Cloudy,
        WeatherIcon::Fog,
        WeatherIcon::Drizzle,
        WeatherIcon::Rain,
        WeatherIcon::Snow,
        WeatherIcon::Thunder,
    ];

    fn covered(rgba: &[u8]) -> usize {
        rgba.chunks(4).filter(|p| p[3] > 128).count()
    }

    #[test]
    fn every_icon_is_drawn_inside_its_square_with_smooth_edges() {
        for icon in ALL {
            let px = render(icon, 64, false, None);
            assert_eq!(px.len(), 64 * 64 * 4);
            let c = covered(&px);
            assert!(c > 300 && c < 64 * 64 * 3 / 4, "{icon:?} covers {c} pixels");
            assert!(px.chunks(4).any(|p| p[3] > 0 && p[3] < 255), "{icon:?} has hard edges only");
            // nothing touches the border of the square
            for i in 0..64 {
                for (x, y) in [(i, 0), (i, 63), (0, i), (63, i)] {
                    assert_eq!(px[(y * 64 + x) * 4 + 3], 0, "{icon:?} touches the border at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn one_colour_icons_use_only_that_colour() {
        for icon in ALL {
            let px = render(icon, 48, true, Some((10, 200, 30)));
            for p in px.chunks(4).filter(|p| p[3] > 0) {
                assert_eq!((p[0], p[1], p[2]), (10, 200, 30));
            }
        }
    }

    #[test]
    fn the_conditions_look_different() {
        let all: Vec<Vec<u8>> = ALL.iter().map(|i| render(*i, 32, false, None)).collect();
        for a in 0..all.len() {
            for b in a + 1..all.len() {
                assert_ne!(all[a], all[b], "{:?} and {:?} are the same picture", ALL[a], ALL[b]);
            }
        }
    }

    #[test]
    fn a_big_icon_is_drawn_quickly_once() {
        let t = std::time::Instant::now();
        for icon in ALL {
            let _ = render(icon, 128, false, None);
        }
        assert!(t.elapsed() < std::time::Duration::from_secs(5), "{:?}", t.elapsed());
    }
}
