//! The analysis behind the Spectrum cards L / R / MIX / MIX 2 (`cards` layout).
//!
//! Each card has its own audio source (`audio_cards.rs`), FFT size, number of bars, frequency
//! window, normalization, compressor, gain and smoothing (`dash::spectrum_cards::CardsSpectrum`).
//! `main.rs` creates a [`CardsSpectrum`] at start-up and calls [`CardsSpectrum::update`] in the
//! loop; the result goes to the dash screen through `dash::spectrum_cards::set_spectrum_frame`.

use crate::audio::SAMPLE_RATE;
use crate::audio_cards::{Captures, Source, Spec};
use crate::spectrum::PeakTracker;
use crate::tiles::dash::spectrum_cards::{self, ChannelSettings, SpectrumFrame, LEFT, MIX, MIX2, RIGHT};
use crate::tiles::dash::Settings;
use rustfft::num_complex::Complex32;
use rustfft::FftPlanner;
use std::sync::Arc;

/// One Spectrum card: where it listens, its FFT and its animated bars.
struct Card {
    source: Source,
    fft: Processor,
    heights: Vec<f32>,
    peaks: PeakTracker,
}

pub struct CardsSpectrum {
    /// L, R, MIX, MIX 2; empty when the `cards` layout has no Spectrum card.
    cards: Vec<Card>,
}

impl CardsSpectrum {
    /// Starts the audio captures the Spectrum cards need (none when there is no such card).
    pub fn start(s: &Settings) -> CardsSpectrum {
        if !spectrum_cards::cards_have_spectrum(s) {
            return CardsSpectrum { cards: Vec::new() };
        }
        let mut captures = Captures::default();
        let cards = s
            .cards_spectrum
            .ch
            .iter()
            .map(|c| {
                let fft = Processor::new(c.fft as usize, c.bars as usize, c.min_hz as f32, c.max_hz as f32);
                let n = fft.bars.len();
                Card { source: captures.source(Spec::parse(&c.source)), fft, heights: vec![0.0; n], peaks: PeakTracker::new(n) }
            })
            .collect();
        eprintln!(
            "Cards Spectrum audio sources: L={:?}, R={:?}, MIX={:?}, MIX 2={:?}",
            s.cards_spectrum.ch[LEFT].source, s.cards_spectrum.ch[RIGHT].source, s.cards_spectrum.ch[MIX].source, s.cards_spectrum.ch[MIX2].source
        );
        CardsSpectrum { cards }
    }

    /// Reads the latest audio, recomputes the bars and hands them to the dash screen.
    /// `dt` = seconds since the last update (for the falling peaks).
    pub fn update(&mut self, s: &Settings, dt: f32) {
        if self.cards.is_empty() {
            return;
        }
        for (i, (card, cfg)) in self.cards.iter_mut().zip(&s.cards_spectrum.ch).enumerate() {
            let (l, r) = card.source.latest(card.fft.size);
            match i {
                LEFT => card.fft.process(&l, cfg),
                RIGHT => card.fft.process(&r, cfg),
                _ => {
                    let mix: Vec<f32> = l.iter().zip(&r).map(|(l, r)| (l + r) * 0.5).collect();
                    card.fft.process(&mix, cfg)
                }
            }
            // Each card's own controls go after the FFT normalization, so the gain is not
            // cancelled by the auto normalization.
            apply_controls(&mut card.fft.bars, cfg.compressor, cfg.gain);
            let smooth = cfg.smoothing as f32 / 100.0;
            for (h, &target) in card.heights.iter_mut().zip(&card.fft.bars) {
                let alpha = if target > *h { 1.0 - smooth * 0.75 } else { 1.0 - smooth * 0.92 };
                *h += (target - *h) * alpha.clamp(0.03, 1.0);
            }
            card.peaks.update(&card.heights, dt);
        }
        let mut frame = SpectrumFrame::default();
        for (i, card) in self.cards.iter().enumerate() {
            frame.heights[i] = card.heights.clone();
            frame.peaks[i] = card.peaks.peaks().to_vec();
        }
        spectrum_cards::set_spectrum_frame(frame);
    }
}

/// FFT + logarithmic bucketing into bars, normalized 0..1.
struct Processor {
    size: usize,
    fft: Arc<dyn rustfft::Fft<f32>>,
    hann: Vec<f32>,
    bins: Vec<(usize, usize)>,
    buffer: Vec<Complex32>,
    bars: Vec<f32>,
    running_max: f32,
}

impl Processor {
    fn new(size: usize, bar_count: usize, min_hz: f32, max_hz: f32) -> Self {
        let size = if [256, 512, 1024, 2048].contains(&size) { size } else { 1024 };
        let fft = FftPlanner::<f32>::new().plan_fft_forward(size);
        let hann = crate::hann_window(size);
        let bins = bar_bins(size, bar_count.clamp(16, 96), min_hz, max_hz);
        let bars = vec![0.0; bins.len()];
        Self { size, fft, hann, bins, buffer: vec![Complex32::new(0.0, 0.0); size], bars, running_max: 1e-6 }
    }

    fn process(&mut self, samples: &[f32], cfg: &ChannelSettings) {
        for i in 0..self.size {
            let sample = samples.get(i).copied().unwrap_or(0.0);
            self.buffer[i] = Complex32::new(sample * self.hann[i], 0.0);
        }
        self.fft.process(&mut self.buffer);
        let nyquist = self.size / 2;
        let mut frame_max = 1e-6f32;
        for (bar, &(lo, hi)) in self.bars.iter_mut().zip(&self.bins) {
            let mut peak = 0.0f32;
            for bin in lo..hi.min(nyquist) {
                peak = peak.max(self.buffer[bin].norm());
            }
            *bar = peak;
            frame_max = frame_max.max(peak);
        }
        let reference = if cfg.auto_normalize {
            // Adaptive: follows the recent peaks and slowly lets go.
            self.running_max = if frame_max > self.running_max { frame_max } else { self.running_max * 0.98 };
            self.running_max.max(1e-6)
        } else {
            // Fixed: scaled by the FFT length and a constant reference, so loud moments never
            // change the scale of the next frames.
            let sensitivity = cfg.fixed_scale.clamp(10, 500) as f32 / 100.0;
            self.size as f32 * (0.05 / sensitivity)
        };
        for bar in &mut self.bars {
            *bar = (*bar / reference).clamp(0.0, 1.0);
        }
    }
}

/// The (lo, hi) FFT bins of each bar, spaced logarithmically between `min_hz` and `max_hz`.
fn bar_bins(fft_size: usize, bar_count: usize, min_hz: f32, max_hz: f32) -> Vec<(usize, usize)> {
    let bin_hz = SAMPLE_RATE as f32 / fft_size as f32;
    let nyquist_bin = fft_size / 2;
    let lo_hz = min_hz.clamp(20.0, 20_000.0);
    let ratio = max_hz.clamp(min_hz + 1.0, 20_000.0) / lo_hz;
    (0..bar_count)
        .map(|i| {
            let f_lo = lo_hz * ratio.powf(i as f32 / bar_count as f32);
            let f_hi = lo_hz * ratio.powf((i + 1) as f32 / bar_count as f32);
            let bin_lo = ((f_lo / bin_hz) as usize).min(nyquist_bin.saturating_sub(1));
            let bin_hi = (((f_hi / bin_hz) as usize) + 1).clamp(bin_lo + 1, nyquist_bin);
            (bin_lo, bin_hi)
        })
        .collect()
}

/// Gain is 0..100 with 50 as unity (0.0x..2.0x). The compressor is a soft-knee curve
/// y = x(1+k)/(1+kx): quieter bars rise relative to louder ones, with y(0)=0 and y(1)=1, so
/// it never reduces the Spectrum's full height.
fn apply_controls(bars: &mut [f32], compressor: u32, gain: u32) {
    let gain_factor = gain.min(100) as f32 / 50.0;
    let curve = compressor.min(100) as f32 / 100.0 * 4.0;
    for bar in bars.iter_mut() {
        let value = (*bar * gain_factor).clamp(0.0, 1.0);
        *bar = if curve > 0.0 { (value * (1.0 + curve) / (1.0 + curve * value)).clamp(0.0, 1.0) } else { value };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_controls_keep_the_full_range() {
        let mut bars = [0.0, 0.25, 1.0];
        apply_controls(&mut bars, 0, 50);
        assert_eq!(bars, [0.0, 0.25, 1.0]);
        let mut bars = [0.0, 0.25, 1.0];
        apply_controls(&mut bars, 100, 50);
        assert_eq!(bars[0], 0.0);
        assert!(bars[1] > 0.25);
        assert!((bars[2] - 1.0).abs() < 1e-6);
        let mut bars = [0.4];
        apply_controls(&mut bars, 0, 100);
        assert!((bars[0] - 0.8).abs() < 1e-6);
    }

    #[test]
    fn a_tone_lights_the_bar_of_its_frequency() {
        let cfg = ChannelSettings::default();
        let mut p = Processor::new(1024, 48, cfg.min_hz as f32, cfg.max_hz as f32);
        let tone: Vec<f32> = (0..1024).map(|i| (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / SAMPLE_RATE as f32).sin()).collect();
        p.process(&tone, &cfg);
        let loudest = p.bars.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0;
        let (lo, hi) = p.bins[loudest];
        let bin_hz = SAMPLE_RATE as f32 / 1024.0;
        // a Hann window spreads the tone over the neighbouring bins: allow one bin either side
        assert!(((lo as f32 - 1.0) * bin_hz..=(hi as f32 + 1.0) * bin_hz).contains(&1000.0), "bar {loudest} = bins {lo}..{hi}");
        assert!(p.bars.iter().all(|b| (0.0..=1.0).contains(b)));
    }
}
