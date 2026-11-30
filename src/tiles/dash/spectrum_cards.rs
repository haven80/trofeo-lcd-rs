//! The Spectrum cards of the `cards` layout: `spectrum` (left and right side by side, or one of
//! them, or mixed), `spectrum_l`, `spectrum_r`, `spectrum_mix` and `spectrum_mix_2`.
//!
//! Each of the four (L, R, MIX, MIX 2) has its own options (`cards_spectrum_<left|right|mix|mix2>_*`):
//! the sound device it listens to, FFT size, number of bars, frequency window, fixed or
//! following scale, gain, compressor and smoothing. The bars are computed by `cards_spectrum.rs`
//! (main program) and handed over before each draw through [`set_spectrum_frame`].

use super::*;
use std::cell::RefCell;
use std::hash::{Hash, Hasher};

pub fn is_spectrum(kind: PKind) -> bool {
    matches!(kind, PKind::Spectrum | PKind::SpectrumLeft | PKind::SpectrumRight | PKind::SpectrumMix | PKind::SpectrumMix2)
}

/// True when the `cards` layout has at least one Spectrum card.
pub fn cards_have_spectrum(s: &Settings) -> bool {
    s.cards.iter().flatten().any(|k| is_spectrum(*k))
}

// ------------------------------------------------------------------ settings

/// How the bars of a Spectrum card are drawn (`cards_spectrum_style`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardStyle {
    Bars,
    Led,
    Mirror,
}

impl CardStyle {
    fn parse(value: &str) -> Option<Self> {
        Some(match value.trim().to_ascii_lowercase().as_str() {
            "bars" | "classic" => Self::Bars,
            "led" | "segments" => Self::Led,
            "mirror" | "mirrored" => Self::Mirror,
            _ => return None,
        })
    }
}

/// What the plain `spectrum` card shows (`cards_spectrum_channel`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardChannel {
    Combined,
    Left,
    Right,
    Stereo,
}

impl CardChannel {
    fn parse(value: &str) -> Option<Self> {
        Some(match value.trim().to_ascii_lowercase().as_str() {
            "combined" | "mono" | "mix" => Self::Combined,
            "left" | "l" => Self::Left,
            "right" | "r" => Self::Right,
            "stereo" | "lr" | "l_r" => Self::Stereo,
            _ => return None,
        })
    }
}

/// Index of each card in [`CardsSpectrum::ch`] and in the frame.
pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;
pub const MIX: usize = 2;
pub const MIX2: usize = 3;
/// The part of the `cards_spectrum_<key>_...` config keys.
const KEYS: [&str; 4] = ["left", "right", "mix", "mix2"];

/// The options of one Spectrum card (`cards_spectrum_<left|right|mix|mix2>_...`).
#[derive(Clone, PartialEq, Debug)]
pub struct ChannelSettings {
    /// Sound device: `output|<encoded endpoint id>|` or `input|<encoded endpoint id>|`; an
    /// empty id = the default one. `output||` = the main capture (`audio_device`).
    pub source: String,
    /// 0-100.
    pub compressor: u32,
    /// 0-100, 50 = unchanged.
    pub gain: u32,
    /// The scale follows the recent peaks (otherwise a fixed scale, the default: no pumping).
    pub auto_normalize: bool,
    /// Sensitivity of the fixed scale, % (100 = standard).
    pub fixed_scale: u32,
    /// 256, 512, 1024 or 2048.
    pub fft: u32,
    /// 16-96.
    pub bars: u32,
    /// 0 = immediate, 100 = very smooth.
    pub smoothing: u32,
    /// Frequency window, Hz.
    pub min_hz: u32,
    pub max_hz: u32,
}

impl Default for ChannelSettings {
    fn default() -> Self {
        ChannelSettings {
            source: "output||".into(),
            compressor: 0,
            gain: 50,
            auto_normalize: false,
            fixed_scale: 100,
            fft: 1024,
            bars: 48,
            smoothing: 50,
            min_hz: 32,
            max_hz: 16_000,
        }
    }
}

/// The options of the Spectrum cards (`Settings::cards_spectrum`).
#[derive(Clone, PartialEq, Debug)]
pub struct CardsSpectrum {
    pub style: CardStyle,
    pub channel: CardChannel,
    /// L, R, MIX, MIX 2 (see [`LEFT`] ...).
    pub ch: [ChannelSettings; 4],
}

impl Default for CardsSpectrum {
    fn default() -> Self {
        CardsSpectrum { style: CardStyle::Bars, channel: CardChannel::Stereo, ch: Default::default() }
    }
}

impl CardsSpectrum {
    pub fn parse(file: &ConfigFile) -> anyhow::Result<CardsSpectrum> {
        let mut s = CardsSpectrum::default();
        let num = |key: &str, lo: u32, hi: u32| -> anyhow::Result<Option<u32>> {
            match file.get_u32(key).map_err(|e| anyhow::anyhow!(e))? {
                None => Ok(None),
                Some(v) if (lo..=hi).contains(&v) => Ok(Some(v)),
                Some(v) => anyhow::bail!("{key}: must be between {lo} and {hi} (got {v})"),
            }
        };
        if let Some(v) = file.get("cards_spectrum_style") {
            s.style = CardStyle::parse(v).ok_or_else(|| anyhow::anyhow!("cards_spectrum_style: '{v}' not valid (bars | led | mirror)"))?;
        }
        if let Some(v) = file.get("cards_spectrum_channel") {
            s.channel = CardChannel::parse(v)
                .ok_or_else(|| anyhow::anyhow!("cards_spectrum_channel: '{v}' not valid (stereo | combined | left | right)"))?;
        }
        for (i, c) in s.ch.iter_mut().enumerate() {
            let key = |what: &str| format!("cards_spectrum_{}_{what}", KEYS[i]);
            if let Some(v) = file.get(&key("source")) {
                let mut parts = v.split('|');
                let kind = parts.next().unwrap_or("").trim().to_ascii_lowercase();
                if !matches!(kind.as_str(), "output" | "input") || parts.next().is_none() {
                    anyhow::bail!("{}: expected output|<device id>| or input|<device id>|", key("source"));
                }
                c.source = v.trim().to_string();
            }
            if let Some(v) = num(&key("compressor"), 0, 100)? { c.compressor = v; }
            if let Some(v) = num(&key("gain"), 0, 100)? { c.gain = v; }
            if let Some(v) = file.get_bool(&key("auto_normalize")).map_err(|e| anyhow::anyhow!(e))? { c.auto_normalize = v; }
            if let Some(v) = num(&key("fixed_scale"), 10, 500)? { c.fixed_scale = v; }
            if let Some(v) = num(&key("fft"), 256, 2048)? {
                if ![256, 512, 1024, 2048].contains(&v) {
                    anyhow::bail!("{}: use 256, 512, 1024 or 2048", key("fft"));
                }
                c.fft = v;
            }
            if let Some(v) = num(&key("bars"), 16, 96)? { c.bars = v; }
            if let Some(v) = num(&key("smoothing"), 0, 100)? { c.smoothing = v; }
            if let Some(v) = num(&key("min_hz"), 20, 20_000)? { c.min_hz = v; }
            if let Some(v) = num(&key("max_hz"), 20, 20_000)? { c.max_hz = v; }
            // a window the wrong way round is taken from the lower to the higher frequency
            if c.min_hz > c.max_hz {
                std::mem::swap(&mut c.min_hz, &mut c.max_hz);
            }
        }
        Ok(s)
    }
}

// ------------------------------------------------------------------ panel

/// Title and sub-title of a Spectrum card.
pub(super) fn fill_panel(p: &mut Panel) {
    let (title, sub) = match p.kind {
        PKind::Spectrum => ("SPECTRUM", "AUDIO"),
        PKind::SpectrumLeft => ("SPECTRUM L", "LEFT CHANNEL"),
        PKind::SpectrumRight => ("SPECTRUM R", "RIGHT CHANNEL"),
        PKind::SpectrumMix => ("SPECTRUM MIX", "L + R"),
        _ => ("SPECTRUM MIX 2", "L + R"),
    };
    p.title = title.into();
    p.sub = sub.into();
    p.text = true;
}

// ------------------------------------------------------------------ the bars

/// The bar heights and peaks of the four cards ([`LEFT`], [`RIGHT`], [`MIX`], [`MIX2`]).
#[derive(Clone, Default)]
pub struct SpectrumFrame {
    pub heights: [Vec<f32>; 4],
    pub peaks: [Vec<f32>; 4],
}

thread_local! {
    // Per thread: a settings preview rendered elsewhere never mixes with the live screen.
    static FRAME: RefCell<SpectrumFrame> = RefCell::new(SpectrumFrame::default());
}

/// Sets what the Spectrum cards draw next (on this thread).
pub fn set_spectrum_frame(frame: SpectrumFrame) {
    FRAME.with(|f| *f.borrow_mut() = frame);
}

/// Made-up bars for the settings preview.
pub fn set_preview_frame(secs: f64) {
    let t = secs as f32;
    let left: Vec<f32> = (0..48).map(|i| (0.15 + 0.75 * ((i as f32 * 0.31 + t).sin().abs())).clamp(0.0, 1.0)).collect();
    let right: Vec<f32> = (0..48).map(|i| (0.12 + 0.72 * ((i as f32 * 0.29 + t + 0.8).sin().abs())).clamp(0.0, 1.0)).collect();
    let mix: Vec<f32> = left.iter().zip(&right).map(|(l, r)| (l + r) * 0.5).collect();
    let mix2: Vec<f32> = left.iter().zip(&right).map(|(l, r)| (l * 0.35 + r * 0.65).clamp(0.0, 1.0)).collect();
    let heights = [left, right, mix, mix2];
    set_spectrum_frame(SpectrumFrame { peaks: heights.clone(), heights });
}

/// Changes whenever the visible bars change (part of the dash screen's redraw key).
pub(super) fn revision() -> u64 {
    FRAME.with(|f| {
        let f = f.borrow();
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        for v in f.heights.iter().chain(&f.peaks).flatten() {
            ((v.clamp(0.0, 1.0) * 255.0).round() as u8).hash(&mut hasher);
        }
        hasher.finish()
    })
}

/// Draws the bars of a Spectrum card below its title. `(x, y, h)`: the card; `pad`, `inner`,
/// `lbase`, `lcap`: its padding, inner width, title baseline and title size; `ink`: text colour.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(p: &mut Painter, c: &Ctx, panel: &Panel, idx: usize, (x, y, h): (f32, f32, f32), pad: f32, inner: f32, lbase: f32, lcap: f32, ink: Rgb) {
    let style = c.s.cards_spectrum.style;
    let graph_top = lbase + pad * 1.35;
    let graph_bottom = y + h - pad * 0.75;
    let graph_h = (graph_bottom - graph_top).max(8.0);
    let col = lerp_rgb(ink, accent(c.s, idx), 0.58);
    let draw_graph = |p: &mut Painter, values: &[f32], peaks: &[f32], gx: f32, gw: f32, label: Option<&str>| {
        let count = values.len().min(96);
        if count == 0 || gw <= 2.0 {
            return;
        }
        let gap_px = (gw * 0.006).clamp(1.0, 3.0);
        let bar_w = ((gw - gap_px * count.saturating_sub(1) as f32) / count as f32).max(1.0);
        for i in 0..count {
            let level = values[i].clamp(0.0, 1.0);
            let peak = peaks.get(i).copied().unwrap_or(level).clamp(level, 1.0);
            let bh = (graph_h * level).max(if level > 0.025 { 1.5 } else { 0.0 });
            let bx = gx + i as f32 * (bar_w + gap_px);
            match style {
                CardStyle::Bars => {
                    if bh > 0.0 {
                        p.layer.fill_rrect_solid((bx, graph_bottom - bh, bar_w, bh), (bar_w * 0.35).min(2.0), col, 205);
                    }
                }
                CardStyle::Led => {
                    let segments = 12usize;
                    let seg_gap = (graph_h * 0.012).clamp(1.0, 2.0);
                    let seg_h = ((graph_h - seg_gap * (segments - 1) as f32) / segments as f32).max(1.0);
                    let lit = (level * segments as f32).ceil() as usize;
                    for seg in 0..lit.min(segments) {
                        let sy = graph_bottom - (seg as f32 + 1.0) * seg_h - seg as f32 * seg_gap;
                        p.layer.fill_rrect_solid((bx, sy, bar_w, seg_h), (bar_w * 0.25).min(1.5), col, 205);
                    }
                }
                CardStyle::Mirror => {
                    let half = bh * 0.5;
                    let mid = graph_top + graph_h * 0.5;
                    p.layer.fill_rrect_solid((bx, mid - half, bar_w, half * 2.0), (bar_w * 0.3).min(2.0), col, 205);
                }
            }
            let py = if style == CardStyle::Mirror { graph_top + graph_h * 0.5 - graph_h * peak * 0.5 } else { graph_bottom - graph_h * peak };
            if peak > 0.025 {
                p.layer.fill_rrect_solid((bx, py, bar_w, 1.5_f32.max(h * 0.006)), 0.75, ink, 175);
            }
        }
        if let Some(label) = label {
            p.text(gx + 2.0, graph_top + (lcap * 0.8), label, lcap * 0.65, W::Medium, ink, 175);
        }
    };
    FRAME.with(|f| {
        let f = f.borrow();
        let (hs, pk) = (&f.heights, &f.peaks);
        let channel = match panel.kind {
            PKind::SpectrumLeft => CardChannel::Left,
            PKind::SpectrumRight => CardChannel::Right,
            PKind::SpectrumMix | PKind::SpectrumMix2 => CardChannel::Combined,
            _ => c.s.cards_spectrum.channel,
        };
        match channel {
            CardChannel::Combined => match panel.kind {
                PKind::SpectrumMix2 => draw_graph(p, &hs[MIX2], &pk[MIX2], x + pad, inner, None),
                PKind::SpectrumMix => draw_graph(p, &hs[MIX], &pk[MIX], x + pad, inner, None),
                _ => {
                    let combined: Vec<f32> = hs[LEFT].iter().zip(&hs[RIGHT]).map(|(l, r)| (l + r) * 0.5).collect();
                    let combined_peaks: Vec<f32> = pk[LEFT].iter().zip(&pk[RIGHT]).map(|(l, r)| l.max(*r)).collect();
                    draw_graph(p, &combined, &combined_peaks, x + pad, inner, None);
                }
            },
            CardChannel::Left => draw_graph(p, &hs[LEFT], &pk[LEFT], x + pad, inner, None),
            CardChannel::Right => draw_graph(p, &hs[RIGHT], &pk[RIGHT], x + pad, inner, None),
            CardChannel::Stereo => {
                let half_w = (inner - pad * 0.35) * 0.5;
                draw_graph(p, &hs[LEFT], &pk[LEFT], x + pad, half_w, Some("L"));
                draw_graph(p, &hs[RIGHT], &pk[RIGHT], x + pad + half_w + pad * 0.35, half_w, Some("R"));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_cfg(text: &str) -> anyhow::Result<Settings> {
        super::super::parse(&ConfigFile::parse(text).map_err(|e| anyhow::anyhow!(e))?)
    }

    #[test]
    fn the_options_are_read_and_checked() {
        let s = parse_cfg("cards = cpu | spectrum\ncards_spectrum_channel = left\ncards_spectrum_style = led\n").unwrap();
        assert_eq!(s.cards[1], vec![PKind::Spectrum]);
        assert_eq!(s.cards_spectrum.channel, CardChannel::Left);
        assert_eq!(s.cards_spectrum.style, CardStyle::Led);
        let one = parse_cfg("cards_spectrum_mix2_gain = 80\ncards_spectrum_left_fft = 512\ncards_spectrum_right_source = input|0a0b|\n").unwrap();
        assert_eq!(one.cards_spectrum.ch[MIX2].gain, 80);
        assert_eq!(one.cards_spectrum.ch[LEFT].fft, 512);
        assert_eq!(one.cards_spectrum.ch[RIGHT].source, "input|0a0b|");
        assert!(parse_cfg("cards_spectrum_left_fft = 700\n").is_err());
        assert!(parse_cfg("cards_spectrum_left_source = microphone|0a0b|\n").is_err());
        assert!(parse_cfg("cards_spectrum_style = wobbly\n").is_err());
        let swapped = parse_cfg("cards_spectrum_mix_min_hz = 8000\ncards_spectrum_mix_max_hz = 100\n").unwrap();
        assert_eq!((swapped.cards_spectrum.ch[MIX].min_hz, swapped.cards_spectrum.ch[MIX].max_hz), (100, 8000));
        assert_eq!(Settings::default().cards_spectrum, CardsSpectrum::default());
    }

    #[test]
    fn the_five_cards_are_known_and_listed_in_the_editor() {
        let c = parse_cfg("cards = spectrum, spectrum_l | spectrum_r, spectrum_mix, spectrum_mix_2\n").unwrap();
        assert_eq!(c.cards, vec![vec![PKind::Spectrum, PKind::SpectrumLeft], vec![PKind::SpectrumRight, PKind::SpectrumMix, PKind::SpectrumMix2]]);
        assert!(cards_have_spectrum(&c));
        assert!(!cards_have_spectrum(&Settings::default()));
        for name in ["spectrum", "spectrum_l", "spectrum_r", "spectrum_mix", "spectrum_mix_2"] {
            assert!(PKind::parse(name).is_some_and(is_spectrum), "{name}");
            assert!(trofeo_lcd::schema::PANEL_KINDS.iter().any(|(kind, _, _)| *kind == name), "{name} missing from the editor");
        }
    }

    #[test]
    fn a_spectrum_card_draws_its_bars() {
        let eff = effect::Settings::default();
        let env = Env { fps: 30.0, ffmpeg: None, effect: &eff, secs: Some(0.0) };
        let ts = tiles::Settings::default();
        let s = parse_cfg("cards = spectrum_l\n").unwrap();
        let render = |level: f32| {
            set_spectrum_frame(SpectrumFrame { heights: [vec![level; 48], vec![], vec![], vec![]], peaks: Default::default() });
            let mut fb = Framebuffer::new(trofeo_lcd::Resolution::new(480, 480));
            fb.clear(8, 8, 16);
            DashScreen::new().draw(&mut fb, (0, 0, 480, 480), Style::Cards, &WidgetData::default(), ColorMode::Default, &s, &ts, &env);
            fb.as_bytes().to_vec()
        };
        assert_ne!(render(0.0), render(0.9), "the bars show");
    }
}
