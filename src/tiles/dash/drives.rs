//! The DRIVES card (`cards = ..., drives`): one bar per drive letter, filled to how much of it is
//! used, with the free space of all of them in the header.

use super::*;

/// One volume with a drive letter.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct DriveUsage {
    /// `C:`, `D:` ...
    pub name: String,
    pub total: u64,
    pub free: u64,
}

/// Most drives drawn.
const MAX_DRIVES: usize = 6;

pub(super) fn fill_panel(p: &mut Panel) {
    p.title = "DRIVES".into();
    p.drives = drive_usage();
    let free: u64 = p.drives.iter().map(|d| d.free).sum();
    p.sub = format!("{} free", capacity(free));
    // what the other dash layouts show as the big text
    p.hero = capacity(free);
    p.text = true;
}

/// The volumes that have a drive letter, by letter (never the volume label).
fn drive_usage() -> Vec<DriveUsage> {
    let disks = sysinfo::Disks::new_with_refreshed_list();
    let letter_of = |s: &str| {
        let b = s.trim().as_bytes();
        (b.len() >= 2 && b[1] == b':' && b[0].is_ascii_alphabetic()).then(|| format!("{}:", (b[0] as char).to_ascii_uppercase()))
    };
    let mut drives: Vec<DriveUsage> = disks
        .iter()
        .filter(|d| d.total_space() > 0)
        .filter_map(|d| {
            let name = letter_of(&d.mount_point().to_string_lossy()).or_else(|| letter_of(&d.name().to_string_lossy()))?;
            Some(DriveUsage { name, total: d.total_space(), free: d.available_space().min(d.total_space()) })
        })
        .collect();
    drives.sort_by(|a, b| a.name.cmp(&b.name));
    drives.dedup_by(|a, b| a.name == b.name);
    drives.truncate(MAX_DRIVES);
    drives
}

fn capacity(bytes: u64) -> String {
    const TB: f64 = 1_099_511_627_776.0;
    const GB: f64 = 1_073_741_824.0;
    if bytes as f64 >= TB {
        format!("{:.1} TB", bytes as f64 / TB)
    } else {
        format!("{:.0} GB", bytes as f64 / GB)
    }
}

/// The bars, below the title of the card. `(x, y, h)`: the card; `pad`, `inner`, `lbase`, `lcap`:
/// its padding, inner width, title baseline and title size; `ink`: text colour.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(p: &mut Painter, c: &Ctx, panel: &Panel, idx: usize, (x, y, h): (f32, f32, f32), pad: f32, inner: f32, lbase: f32, lcap: f32, ink: Rgb, light: bool) {
    let drives = &panel.drives;
    if drives.is_empty() {
        p.text(x + pad, lbase + pad * 2.0, "NO DRIVES", lcap, W::Medium, ink, 180);
        return;
    }
    let top = lbase + pad * 1.25;
    let bottom = y + h - pad * 1.45 - lcap * 0.45;
    let chart_h = (bottom - top).max(10.0);
    let count = drives.len().min(MAX_DRIVES);
    let gap_x = (inner * 0.045).clamp(4.0, 12.0);
    let bar_w = ((inner - gap_x * (count.saturating_sub(1) as f32)) / count as f32).max(5.0);
    // the card's accent, 10% less saturated
    let acc = accent(c.s, idx);
    let l = luma(acc);
    let desat = |v: u8| (l + (v as f32 - l) * 0.90).round().clamp(0.0, 255.0) as u8;
    let fill = (desat(acc.0), desat(acc.1), desat(acc.2));
    let fill = if light { lerp_rgb(fill, (255, 255, 255), 0.5) } else { fill };
    let track = if light { (205, 211, 222) } else { (36, 43, 57) };
    for (i, drive) in drives.iter().take(count).enumerate() {
        let bx = x + pad + i as f32 * (bar_w + gap_x);
        let used = drive.total.saturating_sub(drive.free) as f32 / drive.total.max(1) as f32;
        let radius = (bar_w * 0.12).min(5.0);
        p.layer.fill_rrect_solid((bx, top, bar_w, chart_h), radius, track, 220);
        let fill_h = (chart_h * used.clamp(0.0, 1.0)).max(2.0);
        p.layer.fill_rrect_solid((bx, bottom - fill_h, bar_w, fill_h), radius, fill, 235);
        let label = drive.name.trim_end_matches(':');
        let label_w = p.width(label, lcap * 0.82, W::Medium);
        p.text(bx + (bar_w - label_w) * 0.5, bottom + lcap * 0.9, label, lcap * 0.82, W::Medium, ink, 190);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_written_in_gb_or_tb() {
        assert_eq!(capacity(500 * 1_073_741_824), "500 GB");
        assert_eq!(capacity(1_759_218_604_442), "1.6 TB");
    }

    #[test]
    fn the_drives_card_is_known_and_drawn() {
        assert_eq!(PKind::parse("drives"), Some(PKind::Drives));
        assert!(trofeo_lcd::schema::PANEL_KINDS.iter().any(|(k, _, _)| *k == "drives"));
        let eff = effect::Settings::default();
        let env = Env { fps: 30.0, ffmpeg: None, effect: &eff, secs: Some(0.0) };
        let ts = tiles::Settings::default();
        let s = Settings { cards: vec![vec![PKind::Drives]], ..Settings::default() };
        let mut fb = Framebuffer::new(trofeo_lcd::Resolution::new(480, 480));
        fb.clear(8, 8, 16);
        DashScreen::new().draw(&mut fb, (0, 0, 480, 480), Style::Cards, &WidgetData::default(), ColorMode::Default, &s, &ts, &env);
        assert!(fb.as_bytes().chunks(3).filter(|px| px != &[8, 8, 16]).count() > 480 * 480 / 4);
    }
}
