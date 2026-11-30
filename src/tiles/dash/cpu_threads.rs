//! `cards_cpu_threads = true`: the CPU card of `cards` shows its value on the left and one live
//! bar per logical processor on the right, with "N cores · M threads" under the bars.

use super::*;

/// Most bars drawn (beyond that they would be thinner than a pixel or two).
const MAX_BARS: usize = 32;

/// "8 cores · 16 threads" (or just the threads when the cores are not known).
pub(super) fn label(threads: usize, cores: Option<usize>) -> String {
    match cores {
        Some(c) if c > 0 => format!("{c} cores · {threads} threads"),
        _ => format!("{threads} threads"),
    }
}

/// Draws the value and the bars; false (nothing drawn) when the card has no per-thread data or
/// is compact, so the usual value is drawn instead.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(p: &mut Painter, c: &Ctx, panel: &Panel, idx: usize, (x, h): (f32, f32), pad: f32, inner: f32, lcap: f32, ink: Rgb, light: bool, compact: bool, hero_top: f32, avail: f32, tw: W) -> bool {
    let threads = &panel.cpu_threads;
    if compact || threads.is_empty() {
        return false;
    }
    let bars_w = inner * 0.53;
    let value_w = inner - bars_w - pad * 0.55;
    let cap = fit_vu(p, &panel.hero, &panel.unit, (avail * 0.9).min(h * 0.5), value_w, tw);
    value_unit(p, x + pad, hero_top + (avail + cap) / 2.0, &panel.hero, &panel.unit, cap, tw, ink, 255, 150);
    let count = threads.len().min(MAX_BARS);
    let gx = x + pad + value_w + pad * 0.55;
    let gap = (bars_w * 0.025).clamp(2.0, 5.0);
    let bw = ((bars_w - gap * count.saturating_sub(1) as f32) / count as f32).max(2.0);
    let top = hero_top + avail * 0.02;
    let bottom = hero_top + avail * 0.66;
    let chart_h = (bottom - top).max(8.0);
    let fill = if light { lerp_rgb(accent(c.s, idx), (255, 255, 255), 0.18) } else { accent(c.s, idx) };
    let track = if light { (205, 211, 222) } else { (34, 42, 57) };
    for (i, usage) in threads.iter().take(count).enumerate() {
        let bx = gx + i as f32 * (bw + gap);
        p.layer.fill_rrect_solid((bx, top, bw, chart_h), (bw * 0.22).min(2.5), track, 225);
        let fh = chart_h * (usage.clamp(0.0, 100.0) / 100.0);
        if fh > 0.5 {
            p.layer.fill_rrect_solid((bx, bottom - fh, bw, fh), (bw * 0.22).min(2.5), fill, 245);
        }
    }
    if !panel.cpu_threads_label.is_empty() {
        let size = (lcap * 0.72).clamp(7.0, 12.0);
        let w = p.width(&panel.cpu_threads_label, size, W::Regular);
        p.text(gx + (bars_w - w).max(0.0) * 0.5, bottom + size * 0.95, &panel.cpu_threads_label, size, W::Regular, ink, 125);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_counts_cores_and_threads() {
        assert_eq!(label(16, Some(8)), "8 cores · 16 threads");
        assert_eq!(label(4, None), "4 threads");
    }

    #[test]
    fn the_bars_are_drawn_only_when_asked() {
        let eff = effect::Settings::default();
        let env = Env { fps: 30.0, ffmpeg: None, effect: &eff, secs: Some(0.0) };
        let ts = tiles::Settings::default();
        let d = WidgetData { cpu_pct: 40.0, cpu_temp: Some(60.0), cpu_threads: vec![90.0; 8], cpu_cores: Some(4), ..Default::default() };
        let render = |threads: bool| {
            let s = Settings { cards: vec![vec![PKind::Cpu]], cards_cpu_threads: threads, ..Settings::default() };
            let mut fb = Framebuffer::new(trofeo_lcd::Resolution::new(480, 480));
            fb.clear(8, 8, 16);
            DashScreen::new().draw(&mut fb, (0, 0, 480, 480), Style::Cards, &d, ColorMode::Default, &s, &ts, &env);
            fb.as_bytes().to_vec()
        };
        assert_ne!(render(false), render(true));
        assert!(!Settings::default().cards_cpu_threads, "off by default");
    }
}
