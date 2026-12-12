//! The `calendar`, `weather` and `forecast` elements of a free layout (3.8.0).
//!
//! The icons are drawn once and kept (see `weather_art`), the calendar is plain text and a disc
//! for today: all of it costs a few small drawings a frame, and nothing at all while the layout
//! is not on the screen.

use super::*;
use trofeo_lcd::calendar;
use trofeo_lcd::free::SpecShape;

type Area = (u32, u32, u32, u32);

fn muted(c: Rgb, by: f32) -> Rgb {
    let m = |a: u8| (a as f32 + (128.0 - a as f32) * by).round() as u8;
    (m(c.0), m(c.1), m(c.2))
}

/// The biggest text scale that keeps `text` within `max_w` and `max_h` pixels.
fn fit_box(text: &str, max_w: f32, max_h: f32) -> u32 {
    let mut scale = 60u32;
    while scale > 1 && (Framebuffer::text_width(text, scale) as f32 > max_w || Framebuffer::text_height(scale) as f32 > max_h) {
        scale -= 1;
    }
    scale
}

/// Draws `text` centred on `(cx, cy)`.
fn centred(fb: &mut Framebuffer, area: Area, cx: f32, cy: f32, text: &str, c: Rgb, scale: u32) {
    let (tw, th) = (Framebuffer::text_width(text, scale) as f32, Framebuffer::text_height(scale) as f32);
    put_text(fb, area, cx - tw / 2.0, cy - th / 2.0, text, c, scale);
}

pub fn draw_calendar(fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), text_color: Rgb) {
    use chrono::Datelike;
    let (x, y, w, h) = rect;
    if w < 28.0 || h < 28.0 {
        return;
    }
    let now = Local::now();
    let today = now.date_naive();
    let days = crate::calendar_view::days_for(today.year());
    let month = calendar::month_grid(today.year(), today.month(), days.sunday_first);
    let _font = FontGuard::new(e);
    let ink = e.color.unwrap_or(text_color);
    let accent = e.color2.unwrap_or((0xFF, 0x6B, 0x35));
    let (cw, rh) = (w / 7.0, h / 8.4);
    // title: month and year
    let title = format!("{} {}", i18n::month_name(today.month0()).to_uppercase(), today.year());
    let ts = fit_box(&title, w, rh * 1.05);
    centred(fb, area, x + w / 2.0, y + rh * 0.65, &title, ink, ts);
    // weekdays
    let head: Vec<String> = calendar::week_header(days.sunday_first).iter().map(|d| i18n::weekday_short(*d).to_string()).collect();
    let hs = head.iter().map(|t| fit_box(t, cw * 0.92, rh * 0.5)).min().unwrap_or(1);
    for (i, t) in head.iter().enumerate() {
        centred(fb, area, x + cw * (i as f32 + 0.5), y + rh * 1.75, t, muted(ink, 0.45), hs);
    }
    let ns = fit_box("88", cw * 0.78, rh * 0.62);
    for (row, week) in month.weeks.iter().enumerate() {
        let cy = y + rh * (2.7 + row as f32);
        for (col, day) in week.iter().enumerate() {
            let Some(day) = day else { continue };
            let cx = x + cw * (col as f32 + 0.5);
            let date = chrono::NaiveDate::from_ymd_opt(today.year(), today.month(), *day).unwrap_or(today);
            let weekend = matches!(date.weekday(), chrono::Weekday::Sat | chrono::Weekday::Sun);
            let holiday = calendar::is_holiday(&days.list, &days.extra, date);
            let mut c = if holiday { e.hot_color } else if weekend { muted(ink, 0.3) } else { ink };
            if date == today {
                let r = (cw.min(rh) * 0.46).max(6.0);
                draw_ring(fb, area, (cx, cy), r, 1.0, 1.0, accent, accent, None);
                c = (0xFF, 0xFF, 0xFF);
            }
            centred(fb, area, cx, cy, &day.to_string(), c, ns);
        }
    }
}

/// Draws a temperature as a number with a small ring for the degree (the pixel font has none).
fn temp(fb: &mut Framebuffer, area: Area, x: f32, y: f32, value: f32, scale: u32, c: Rgb) -> f32 {
    let text = format!("{:.0}", value);
    let (tw, th) = (Framebuffer::text_width(&text, scale) as f32, Framebuffer::text_height(scale) as f32);
    put_text(fb, area, x, y, &text, c, scale);
    let r = (th * 0.13).max(1.6);
    draw_ring(fb, area, (x + tw + r * 1.6, y + r * 1.6), r, 0.38, 1.0, c, c, None);
    tw + r * 3.6
}

fn temp_width(value: f32, scale: u32) -> f32 {
    let th = Framebuffer::text_height(scale) as f32;
    Framebuffer::text_width(&format!("{:.0}", value), scale) as f32 + (th * 0.13).max(1.6) * 3.6
}

impl FreeScreen {
    /// The picture of an icon, drawn the first time and kept.
    fn icon_picture(&mut self, icon: crate::weather_icon::WeatherIcon, size: u32, light: bool, mono: Option<Rgb>) -> Arc<Picture> {
        let key = (icon as u8, size, light, mono);
        if let Some(p) = self.icons.get(&key) {
            return Arc::clone(p);
        }
        if self.icons.len() > 48 {
            self.icons.clear();
        }
        let pic = Arc::new(Picture { w: size, h: size, rgba: crate::weather_art::cached(icon, size, light, mono).as_ref().clone() });
        self.icons.insert(key, Arc::clone(&pic));
        pic
    }

    pub(super) fn draw_weather_icon(&mut self, fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), wd: &layouts::WidgetData) {
        let (x, y, w, h) = rect;
        let size = w.min(h).round() as u32;
        let Some(weather) = wd.weather.as_ref() else { return };
        if size < 8 {
            return;
        }
        let pic = self.icon_picture(weather.icon, size, e.light, e.color);
        blit(fb, area, x + (w - size as f32) / 2.0, y + (h - size as f32) / 2.0, &pic, 1.0);
    }

    pub(super) fn draw_forecast(&mut self, fb: &mut Framebuffer, area: Area, e: &Element, rect: (f32, f32, f32, f32), wd: &layouts::WidgetData, text_color: Rgb) {
        let (x, y, w, h) = rect;
        let Some(weather) = wd.weather.as_ref() else { return };
        let fahrenheit = opts().weather_fahrenheit;
        let days: Vec<_> = weather.forecast.iter().skip(e.from as usize).take(e.days as usize).collect();
        if days.is_empty() || w < 20.0 || h < 20.0 {
            return;
        }
        let _font = FontGuard::new(e);
        let ink = e.color.unwrap_or(text_color);
        let dim = muted(ink, 0.45);
        let line = e.color2.unwrap_or_else(|| muted(ink, 0.8));
        let n = days.len() as f32;
        if e.shape == SpecShape::Column {
            let rh = h / n;
            for (i, d) in days.iter().enumerate() {
                let top = y + rh * i as f32;
                let cy = top + rh / 2.0;
                if i > 0 {
                    blend_rect(fb, area, x, top, w, 1.0, line, 0.35);
                }
                let label = i18n::weekday_short(d.weekday);
                let ls = fit_box(label, w * 0.27, rh * 0.3);
                let lh = Framebuffer::text_height(ls) as f32;
                put_text(fb, area, x, cy - lh / 2.0, label, dim, ls);
                let isz = (rh * 0.78).min(w * 0.2).round() as u32;
                if isz >= 8 {
                    let pic = self.icon_picture(d.icon, isz, e.light, e.color);
                    blit(fb, area, x + w * 0.42 - isz as f32 / 2.0, cy - isz as f32 / 2.0, &pic, 1.0);
                }
                let hi = d.temp_max_in(fahrenheit);
                let lo = d.temp_min_in(fahrenheit);
                let hs = fit_box("-88", w * 0.2, rh * 0.52);
                let lsz = (hs * 2 / 3).max(1);
                let right = x + w;
                let lw = temp_width(lo, lsz);
                let hw = temp_width(hi, hs);
                let lh2 = Framebuffer::text_height(lsz) as f32;
                temp(fb, area, right - lw, cy - lh2 / 2.0 + rh * 0.08, lo, lsz, dim);
                temp(fb, area, right - lw - rh * 0.18 - hw, cy - Framebuffer::text_height(hs) as f32 / 2.0, hi, hs, ink);
            }
        } else {
            let cw = w / n;
            for (i, d) in days.iter().enumerate() {
                let left = x + cw * i as f32;
                let cx = left + cw / 2.0;
                let label = i18n::weekday_short(d.weekday);
                let ls = fit_box(label, cw * 0.8, (h * 0.12).min(cw * 0.3));
                let isz = (cw * 0.72).min(h * 0.4).round().max(0.0) as u32;
                let hi = d.temp_max_in(fahrenheit);
                let lo = d.temp_min_in(fahrenheit);
                let hs = fit_box("-88", cw * 0.62, (h * 0.16).min(cw * 0.3));
                let lsz = (hs * 3 / 4).max(1);
                let (lh, th) = (Framebuffer::text_height(ls) as f32, Framebuffer::text_height(hs) as f32);
                let gap = h * 0.05;
                // the stack (weekday, icon, temperatures) sits in the middle of the box
                let stack = lh + gap + isz as f32 + gap + th;
                let top = y + (h - stack).max(0.0) / 2.0;
                centred(fb, area, cx, top + lh / 2.0, label, dim, ls);
                if isz >= 8 {
                    let pic = self.icon_picture(d.icon, isz, e.light, e.color);
                    blit(fb, area, cx - isz as f32 / 2.0, top + lh + gap, &pic, 1.0);
                }
                let (hw, lw) = (temp_width(hi, hs), temp_width(lo, lsz));
                let total = hw + cw * 0.05 + lw;
                let ty = top + lh + gap + isz as f32 + gap;
                let sx = cx - total.min(cw) / 2.0;
                temp(fb, area, sx, ty, hi, hs, ink);
                temp(fb, area, sx + hw + cw * 0.05, ty + (Framebuffer::text_height(hs) - Framebuffer::text_height(lsz)) as f32, lo, lsz, dim);
                if i > 0 {
                    blend_rect(fb, area, left, y + h * 0.1, 1.0, h * 0.8, line, 0.3);
                }
            }
        }
    }
}
