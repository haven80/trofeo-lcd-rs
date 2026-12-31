//! The weather bar: a thin strip along the top or the bottom of a screen with the weather
//! now, the next days, the date and the clock. It works on every screen that is drawn
//! inside an area (tiles, deck, orbit, cards, console, blueprint, dots, lanes, pillars,
//! frame, steam and the screens you designed): the screen is given a little less room and
//! the bar takes the rest. It is drawn only when something in it changes (every minute).

use super::*;
use chrono::Datelike;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pos {
    Off,
    Top,
    Bottom,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub pos: Pos,
    pub clock: bool,
    pub date: bool,
    /// Next days shown beside the weather now (0 = none).
    pub days: u32,
    /// Opacity of the panel behind the bar, 0 (see-through) - 100.
    pub opacity: u32,
    /// Black text (on a light panel) instead of white text (on a dark one).
    pub black_text: bool,
    /// Colour of the panel (None = dark for white text, white for black text).
    pub color: Option<Rgb>,
    pub font: FontStyle,
    /// Height as a % of the shorter side of the screen.
    pub size: u32,
    /// Also show the bar on the music layouts.
    pub music: bool,
    /// Also show the bar on the gaming layouts.
    pub gaming: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { pos: Pos::Off, clock: true, date: true, days: 3, opacity: 60, black_text: false, color: None, font: FontStyle::Smooth, size: 11, music: false, gaming: false }
    }
}

pub fn parse(file: &ConfigFile) -> anyhow::Result<Settings> {
    let mut s = Settings::default();
    if let Some(v) = file.get("weather_bar") {
        s.pos = match v.trim().to_ascii_lowercase().as_str() {
            "off" | "false" | "no" | "none" | "spento" => Pos::Off,
            "top" | "up" | "alto" => Pos::Top,
            "bottom" | "down" | "basso" => Pos::Bottom,
            _ => anyhow::bail!("weather_bar: '{v}' not valid (off | top | bottom)"),
        };
    }
    if let Some(v) = file.get_bool("weather_bar_clock").map_err(|e| anyhow::anyhow!(e))? {
        s.clock = v;
    }
    if let Some(v) = file.get_bool("weather_bar_date").map_err(|e| anyhow::anyhow!(e))? {
        s.date = v;
    }
    let num = |key: &str, lo: u32, hi: u32| -> anyhow::Result<Option<u32>> {
        match file.get_u32(key).map_err(|e| anyhow::anyhow!(e))? {
            None => Ok(None),
            Some(v) if (lo..=hi).contains(&v) => Ok(Some(v)),
            Some(v) => anyhow::bail!("{key}: must be between {lo} and {hi} (got {v})"),
        }
    };
    s.days = num("weather_bar_days", 0, 6)?.unwrap_or(s.days);
    s.opacity = num("weather_bar_opacity", 0, 100)?.unwrap_or(s.opacity);
    s.size = num("weather_bar_size", 5, 25)?.unwrap_or(s.size);
    if let Some(v) = file.get("weather_bar_text") {
        s.black_text = match v.trim().to_ascii_lowercase().as_str() {
            "white" | "bianco" => false,
            "black" | "nero" => true,
            _ => anyhow::bail!("weather_bar_text: '{v}' not valid (white | black)"),
        };
    }
    if let Some(v) = file.get("weather_bar_color") {
        s.color = Some(parse_rgb("weather_bar_color", v)?);
    }
    if let Some(v) = file.get("weather_bar_font") {
        s.font = match v.trim().to_ascii_lowercase().as_str() {
            "smooth" | "liscio" => FontStyle::Smooth,
            "pixel" | "normal" | "normale" => FontStyle::Pixel,
            _ => anyhow::bail!("weather_bar_font: '{v}' not valid (smooth | pixel)"),
        };
    }
    if let Some(v) = file.get_bool("weather_bar_music").map_err(|e| anyhow::anyhow!(e))? {
        s.music = v;
    }
    if let Some(v) = file.get_bool("weather_bar_gaming").map_err(|e| anyhow::anyhow!(e))? {
        s.gaming = v;
    }
    Ok(s)
}

const MARGIN: u32 = 10;

/// Splits `area` into the part for the screen and the bar (None = no bar: off, or too little room).
pub fn split(s: &Settings, area: Rect) -> (Rect, Option<Rect>) {
    let (ax, ay, aw, ah) = area;
    if s.pos == Pos::Off {
        return (area, None);
    }
    let sh = (aw.min(ah) as f32 * s.size as f32 / 100.0).clamp(26.0, 90.0).round() as u32;
    if aw < 240 || ah < sh + MARGIN * 2 + 120 {
        return (area, None);
    }
    match s.pos {
        Pos::Top => ((ax, ay + sh + MARGIN, aw, ah - sh - MARGIN), Some((ax + MARGIN, ay + MARGIN, aw - 2 * MARGIN, sh))),
        _ => ((ax, ay, aw, ah - sh - MARGIN), Some((ax + MARGIN, ay + ah - MARGIN - sh, aw - 2 * MARGIN, sh))),
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Day {
    name: String,
    icon: weather_icon::WeatherIcon,
    hi: String,
    lo: String,
}

#[derive(Clone, Debug, PartialEq)]
struct View {
    /// Icon, temperature, conditions.
    now: Option<(weather_icon::WeatherIcon, String, String)>,
    days: Vec<Day>,
    clock: Option<String>,
    date: Option<String>,
}

fn view(wd: &WidgetData, s: &Settings, now: &chrono::DateTime<Local>) -> View {
    let smooth = s.font == FontStyle::Smooth;
    let fahrenheit = opts().weather_fahrenheit;
    let deg = if smooth { "\u{b0}" } else { "" };
    let unit = if smooth { "\u{b0}" } else if fahrenheit { "F" } else { "C" };
    let case = |t: String| if smooth { nice_case(&t) } else { t };
    let (mut now_w, mut days) = (None, Vec::new());
    if let Some(w) = &wd.weather {
        now_w = Some((w.icon, format!("{:.0}{unit}", w.temp_in(fahrenheit)), case(weather_icon::condition_name(w.icon).to_string())));
        for d in w.forecast.iter().skip(1).take(s.days as usize) {
            days.push(Day {
                name: i18n::weekday_short(d.weekday).to_string(),
                icon: d.icon,
                hi: format!("{:.0}{deg}", d.temp_max_in(fahrenheit)),
                lo: format!("{:.0}{deg}", d.temp_min_in(fahrenheit)),
            });
        }
    }
    let date = s.date.then(|| {
        let month: String = i18n::month_name(now.month0()).chars().take(3).collect();
        format!("{} {} {}", i18n::weekday_short(now.weekday()), now.day(), month.to_uppercase())
    });
    View { now: now_w, days, clock: s.clock.then(|| crate::fmt_clock(now, false)), date }
}

/// An icon (RGBA, from the cache) onto the layer.
fn blit_icon(p: &mut Painter, icon: weather_icon::WeatherIcon, n: u32, light: bool, x: i32, y: i32) {
    let pic = crate::weather_art::cached(icon, n, light, None);
    for py in 0..n {
        for px in 0..n {
            let i = ((py * n + px) * 4) as usize;
            p.layer.over(x + px as i32, y + py as i32, (pic[i], pic[i + 1], pic[i + 2]), pic[i + 3]);
        }
    }
}

fn paint(p: &mut Painter, s: &Settings, v: &View, (w, h): (f32, f32)) {
    let (fill, text) = if s.black_text { ((0xFF, 0xFF, 0xFF), (0x0A, 0x0C, 0x12)) } else { ((0x14, 0x18, 0x26), (0xFF, 0xFF, 0xFF)) };
    let fill = s.color.unwrap_or(fill);
    let alpha = (s.opacity.min(100) * 255 / 100) as u8;
    let radius = (h * 0.32).clamp(6.0, 22.0);
    p.layer.fill_rrect_solid((0.0, 0.0, w, h), radius, fill, alpha);
    if s.opacity >= 15 {
        p.layer.stroke_rrect((0.0, 0.0, w, h), radius, 1.5, text, if s.black_text { 40 } else { 34 });
    }
    let muted = lerp_rgb(text, fill, 0.42);
    let smooth = s.font == FontStyle::Smooth;
    let wt = if smooth { W::Medium } else { W::Regular };
    let pad = (h * 0.3).clamp(8.0, 24.0);
    let mid = h / 2.0;
    let (big, small) = (h * 0.40, h * 0.28);

    // the right side: the clock, and the date to the left of it when there is room
    let mut right = w - pad;
    let mut any_right = false;
    let max_right = (w - 2.0 * pad) * 0.5;
    if let Some(c) = &v.clock {
        let cap = p.fit(c, big, max_right, wt);
        let cw = p.width(c, cap, wt);
        p.text(w - pad - cw, mid + cap / 2.0, c, cap, wt, text, 255);
        right = w - pad - cw;
        any_right = true;
    }
    if let Some(d) = &v.date {
        let dw = p.width(d, small, W::Regular);
        let used = w - pad - right;
        let gap = if any_right { pad } else { 0.0 };
        if used + gap + dw <= max_right {
            p.text(right - gap - dw, mid + small / 2.0, d, small, W::Regular, muted, 255);
            right -= gap + dw;
            any_right = true;
        }
    }
    let limit = if any_right { right - pad * 1.2 } else { w - pad };

    // the left side: the weather now, the conditions and the next days
    let g = h * 0.14;
    let mut x = pad;
    let Some((icon, temp, cond)) = &v.now else {
        p.text(x, mid + small / 2.0, "--", small, W::Regular, muted, 255);
        return;
    };
    let icon_n = (h * 0.74).round().max(8.0) as u32;
    let tw = p.width(temp, big, wt);
    if x + icon_n as f32 + g + tw > limit {
        return;
    }
    blit_icon(p, *icon, icon_n, s.black_text, x as i32, ((h - icon_n as f32) / 2.0).round() as i32);
    x += icon_n as f32 + g;
    p.text(x, mid + big / 2.0, temp, big, wt, text, 255);
    x += tw;

    let sec = pad * 1.2;
    let day_icon = (h * 0.52).round().max(8.0) as u32;
    let day_cap = small * 0.92;
    let widths: Vec<(f32, f32, f32)> =
        v.days.iter().map(|d| (p.width(&d.name, day_cap, wt), p.width(&d.hi, day_cap, W::Regular), p.width(&d.lo, day_cap, W::Regular))).collect();
    let day_w = |i: usize| widths[i].0 + g + day_icon as f32 + g + widths[i].1 + g * 0.8 + widths[i].2;
    let cond_w = p.width(cond, small, W::Regular);
    let all_days: f32 = (0..v.days.len()).map(|i| sec + day_w(i)).sum();
    let show_cond = x + g + cond_w + all_days <= limit;
    if show_cond {
        x += g;
        p.text(x, mid + small / 2.0, cond, small, W::Regular, muted, 255);
        x += cond_w;
    }
    for (i, d) in v.days.iter().enumerate() {
        if x + sec + day_w(i) > limit {
            break;
        }
        p.layer.fill_rrect_solid((x + sec / 2.0 - 1.0, (h * 0.25).round(), 2.0, (h * 0.5).round()), 1.0, text, 45);
        x += sec;
        p.text(x, mid + day_cap / 2.0, &d.name, day_cap, wt, muted, 255);
        x += widths[i].0 + g;
        blit_icon(p, d.icon, day_icon, s.black_text, x as i32, ((h - day_icon as f32) / 2.0).round() as i32);
        x += day_icon as f32 + g;
        p.text(x, mid + day_cap / 2.0, &d.hi, day_cap, W::Regular, text, 255);
        x += widths[i].1 + g * 0.8;
        p.text(x, mid + day_cap / 2.0, &d.lo, day_cap, W::Regular, muted, 255);
        x += widths[i].2;
    }
}

/// The bar, kept between frames (it is drawn again only when something in it changes).
pub struct WeatherBar {
    layer: Layer,
    sig: String,
    /// Number of times it was drawn again (tests).
    pub redraws: u32,
}

impl WeatherBar {
    pub fn new() -> Self {
        WeatherBar { layer: Layer::new(1, 1), sig: String::new(), redraws: 0 }
    }

    /// Lays the bar over `fb` in `rect` (from [`split`]).
    pub fn draw(&mut self, fb: &mut Framebuffer, rect: Rect, wd: &WidgetData, s: &Settings) {
        let now = Local::now();
        let v = view(wd, s, &now);
        let sig = format!("{s:?}|{rect:?}|{v:?}");
        if sig != self.sig {
            if self.layer.w != rect.2 as usize || self.layer.h != rect.3 as usize {
                self.layer = Layer::new(rect.2, rect.3);
            } else {
                self.layer.clear();
            }
            let mut painter = Painter { layer: &mut self.layer, font: s.font };
            paint(&mut painter, s, &v, (rect.2 as f32, rect.3 as f32));
            self.sig = sig;
            self.redraws += 1;
        }
        self.layer.composite_onto(fb, rect.0, rect.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(txt: &str) -> anyhow::Result<Settings> {
        parse(&ConfigFile::parse(txt).unwrap())
    }

    #[test]
    fn the_options_parse_and_the_defaults_are_off() {
        assert_eq!(cfg("").unwrap().pos, Pos::Off);
        let s = cfg("weather_bar = bottom\nweather_bar_clock = false\nweather_bar_days = 5\nweather_bar_opacity = 0\nweather_bar_text = black\nweather_bar_color = #FFFFFF\nweather_bar_font = pixel\nweather_bar_size = 9\n").unwrap();
        assert_eq!((s.pos, s.clock, s.date, s.days, s.opacity, s.black_text, s.size), (Pos::Bottom, false, true, 5, 0, true, 9));
        assert_eq!((s.color, s.font), (Some((255, 255, 255)), FontStyle::Pixel));
        for bad in ["weather_bar = middle", "weather_bar_days = 9", "weather_bar_opacity = 101", "weather_bar_text = red", "weather_bar_size = 2"] {
            assert!(cfg(&format!("{bad}\n")).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_bar_takes_room_from_the_screen_at_the_top_or_the_bottom() {
        let area = (0, 0, 1920, 462);
        assert_eq!(split(&Settings::default(), area), (area, None));
        let top = split(&Settings { pos: Pos::Top, ..Settings::default() }, area);
        let (sa, bar) = (top.0, top.1.unwrap());
        assert!(bar.1 < sa.1 && bar.1 + bar.3 <= sa.1, "{sa:?} {bar:?}");
        assert_eq!(sa.1 + sa.3, 462);
        let bottom = split(&Settings { pos: Pos::Bottom, ..Settings::default() }, area);
        let bar = bottom.1.unwrap();
        assert_eq!(bottom.0, (0, 0, 1920, bar.1 - 0));
        assert!(bar.1 + bar.3 < 462);
        // a screen too small for it keeps all its room
        assert_eq!(split(&Settings { pos: Pos::Top, ..Settings::default() }, (0, 0, 200, 100)), ((0, 0, 200, 100), None));
    }

    #[test]
    fn the_bar_is_drawn_once_and_only_again_when_something_changes() {
        let s = Settings { pos: Pos::Top, clock: false, date: false, ..Settings::default() };
        let wd = crate::layouts::WidgetData::default();
        let (_, bar) = split(&s, (0, 0, 800, 300));
        let mut fb = Framebuffer::new(trofeo_lcd::Resolution::new(800, 300));
        let mut b = WeatherBar::new();
        b.draw(&mut fb, bar.unwrap(), &wd, &s);
        b.draw(&mut fb, bar.unwrap(), &wd, &s);
        assert_eq!(b.redraws, 1);
        b.draw(&mut fb, bar.unwrap(), &wd, &Settings { opacity: 10, ..s.clone() });
        assert_eq!(b.redraws, 2);
    }
}
