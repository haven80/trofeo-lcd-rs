//! The TOP CPU and TOP RAM cards (`cards = ..., top_cpu, top_ram`): the programs that use the most
//! processor or memory right now, one row each, with a thin bar under the name. The same two
//! panels can sit in every dash layout (deck, cards, orbit, console, blueprint, dots, lanes,
//! pillars): where there is no room for a list the first program is the big text and the others
//! are small readings (see [`fill_panel`]).

use super::*;
use trofeo_lcd::procs::{self, Sort};

/// Most rows a panel draws (the free layouts' `procs` element goes up to 10).
pub(super) const MAX_ROWS: usize = 5;

/// One program of the list, already formatted.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct ProcLine {
    pub name: String,
    pub value: String,
    pub unit: String,
    /// How full its bar is (0-1).
    pub frac: f32,
}

pub(super) fn fill_panel(p: &mut Panel, kind: PKind, smooth: bool) {
    let o = opts().top.clone();
    let sort = if kind == PKind::TopCpu { Sort::Cpu } else { Sort::Ram };
    let view = procs::top(sort, &o, (o.count as usize).min(MAX_ROWS));
    p.title = if kind == PKind::TopCpu { i18n::t().top_cpu } else { i18n::t().top_ram }.into();
    p.lines = Vec::new();
    for (i, row) in view.rows.iter().enumerate() {
        let name = row.label(i, o.hide_names);
        let name = if smooth { nice_case(&name) } else { name.to_uppercase() };
        let (value, unit, frac) = if kind == PKind::TopCpu {
            let v = row.cpu_shown(view.cores, o.per_core);
            let value = if v >= 10.0 { format!("{v:.0}") } else { format!("{v:.1}") };
            (value, "%".to_string(), (v / 100.0).clamp(0.0, 1.0))
        } else {
            let (v, u) = procs::mem_parts(row.mem_mb);
            (v, u.to_string(), (row.mem_mb as f32 / view.total_mb.max(1) as f32).clamp(0.0, 1.0))
        };
        p.procs.push(ProcLine { name, value, unit, frac });
    }
    // where the list is not drawn: the first program is the big text, the others small readings
    p.text = true;
    match p.procs.first() {
        Some(first) => {
            p.hero = first.name.clone();
            p.sub = format!("{}{}", first.value, first.unit);
        }
        None => {
            p.hero = "--".into();
            p.sub = "READING".into();
        }
    }
    for line in p.procs.iter().skip(1) {
        p.stats.push(stat(&line.name, line.value.clone(), &line.unit));
    }
    for line in p.procs.iter().take(4) {
        p.rings.push(Ring { label: line.name.clone(), frac: line.frac });
    }
}

/// The rows, below the title of the card. `(x, y, h)`: the card; `pad`, `inner`, `lbase`, `lcap`:
/// its padding, inner width, title baseline and title size; `ink`: text colour; `acc`: the colour of
/// the bars (on a coloured card, the text colour).
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(p: &mut Painter, _c: &Ctx, panel: &Panel, acc: Rgb, (x, y, h): (f32, f32, f32), pad: f32, inner: f32, lbase: f32, lcap: f32, ink: Rgb, light: bool) {
    let lines = &panel.procs;
    if lines.is_empty() {
        p.text(x + pad, lbase + pad * 2.0, "READING...", lcap, W::Medium, ink, 180);
        return;
    }
    let top = lbase + pad * 0.9;
    let bottom = y + h - pad * 0.9;
    let avail = (bottom - top).max(10.0);
    // a row needs about twice the height of the text; fewer programs when the card is small
    let want = lcap * 2.1;
    let n = ((avail / want).floor() as usize).clamp(1, MAX_ROWS).min(lines.len());
    let row_h = avail / n as f32;
    let cap = (row_h * 0.36).clamp(7.0, lcap * 1.25);
    let _ = light;
    for (i, line) in lines.iter().take(n).enumerate() {
        let ry = top + i as f32 * row_h;
        let base = ry + cap * 1.05;
        let value = format!("{}{}", line.value, line.unit);
        let vw = p.width(&value, cap, W::Medium);
        p.text(x + pad + inner - vw, base, &value, cap, W::Medium, ink, 235);
        let name_w = (inner - vw - cap * 0.8).max(8.0);
        p.text(x + pad, base, &clip(p, &line.name, cap, name_w, W::Regular), cap, W::Regular, ink, if i == 0 { 245 } else { 200 });
        let bar_h = (row_h * 0.1).clamp(2.0, 5.0);
        let by = base + cap * 0.55;
        p.layer.fill_rrect_solid((x + pad, by, inner, bar_h), bar_h / 2.0, ink, 55);
        let fw = (inner * line.frac).max(if line.frac > 0.0 { bar_h } else { 0.0 });
        if fw > 0.0 {
            p.layer.fill_rrect_solid((x + pad, by, fw, bar_h), bar_h / 2.0, acc, 235);
        }
    }
}

/// The programs on one line, for the narrow lanes: `CHROME 12%  GAME 8% ...`.
pub(super) fn one_line(panel: &Panel) -> String {
    panel.procs.iter().map(|l| format!("{} {}{}", l.name, l.value, l.unit)).collect::<Vec<_>>().join("   ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cards_are_known_and_drawn_in_every_style() {
        assert_eq!(PKind::parse("top_cpu"), Some(PKind::TopCpu));
        assert_eq!(PKind::parse("top-ram"), Some(PKind::TopRam));
        for k in ["top_cpu", "top_ram"] {
            assert!(trofeo_lcd::schema::PANEL_KINDS.iter().any(|(n, _, _)| *n == k));
        }
        let eff = effect::Settings::default();
        let env = Env { fps: 30.0, ffmpeg: None, effect: &eff, secs: Some(0.0) };
        let ts = tiles::Settings::default();
        for style in [Style::Deck, Style::Cards, Style::Orbit, Style::Console, Style::Blueprint, Style::Dots, Style::Lanes, Style::Pillars] {
            let s = Settings {
                deck: vec![PKind::TopCpu, PKind::TopRam],
                cards: vec![vec![PKind::TopCpu], vec![PKind::TopRam]],
                orbit: vec![PKind::TopCpu, PKind::TopRam],
                console: vec![PKind::TopCpu, PKind::TopRam],
                blueprint: vec![PKind::TopCpu, PKind::TopRam],
                dots: vec![PKind::TopCpu, PKind::TopRam],
                lanes: vec![PKind::TopCpu, PKind::TopRam],
                pillars: vec![PKind::TopCpu, PKind::TopRam],
                ..Settings::default()
            };
            let mut fb = Framebuffer::new(trofeo_lcd::Resolution::new(960, 480));
            fb.clear(8, 8, 16);
            DashScreen::new().draw(&mut fb, (0, 0, 960, 480), style, &WidgetData::default(), ColorMode::Default, &s, &ts, &env);
            assert!(fb.as_bytes().chunks(3).filter(|px| px != &[8, 8, 16]).count() > 960 * 480 / 40, "{style:?} drew almost nothing");
        }
    }

    #[test]
    fn a_line_of_the_list_shows_the_name_the_value_and_the_unit() {
        let mut p = Panel {
            kind: PKind::TopCpu,
            title: String::new(),
            sub: String::new(),
            hero: String::new(),
            unit: String::new(),
            frac: None,
            series: None,
            stats: Vec::new(),
            rings: Vec::new(),
            lines: Vec::new(),
            text: false,
            fan: None,
            drives: Vec::new(),
            procs: vec![ProcLine { name: "GAME".into(), value: "12".into(), unit: "%".into(), frac: 0.12 }, ProcLine { name: "CHROME".into(), value: "1.2".into(), unit: "GB".into(), frac: 0.1 }],
            cpu_threads: Vec::new(),
            cpu_threads_label: String::new(),
        };
        assert_eq!(one_line(&p), "GAME 12%   CHROME 1.2GB");
        p.procs.clear();
        assert_eq!(one_line(&p), "");
    }
}
