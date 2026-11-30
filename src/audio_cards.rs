//! Audio sources of the Spectrum cards L / R / MIX / MIX 2 (`cards` layout).
//!
//! Each of those cards can listen to its own sound device (an output listened to as loopback,
//! or an input such as a microphone), picked in the settings editor and stored as
//! `output|<encoded id>|` or `input|<encoded id>|`. A card left on the default output just reads
//! the left/right channels of the main capture (`audio::take_latest_stereo`), so it costs nothing
//! extra; any other choice gets its own WASAPI capture thread and ring buffer, shared by the
//! cards that picked the same device.

use crate::audio::{self, SAMPLE_RATE};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// About half a second of stereo frames, like the main ring buffer.
const RING_CAPACITY: usize = SAMPLE_RATE as usize / 2;

type Ring = Arc<Mutex<VecDeque<(f32, f32)>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Output,
    Input,
}

/// Which device a card listens to: `id` is the encoded endpoint ID (`None` = the default one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spec {
    pub kind: Kind,
    pub id: Option<String>,
}

impl Spec {
    /// Reads `output|<id>|` / `input|<id>|` (anything after the second `|` is ignored).
    pub fn parse(raw: &str) -> Spec {
        let mut parts = raw.split('|');
        let kind = if parts.next().unwrap_or("output").trim().eq_ignore_ascii_case("input") { Kind::Input } else { Kind::Output };
        let id = parts.next().unwrap_or("").trim();
        Spec { kind, id: (!id.is_empty()).then(|| id.to_string()) }
    }

    /// The default output, which is what the main capture already listens to.
    fn is_main(&self) -> bool {
        self.kind == Kind::Output && self.id.is_none()
    }
}

/// Where a card's samples come from.
#[derive(Clone)]
pub enum Source {
    /// The main capture (`audio_device`, or the default output).
    Main,
    /// A capture of its own.
    Own(Ring),
}

impl Source {
    /// The latest `n` left and right samples, zero-padded at the front.
    pub fn latest(&self, n: usize) -> (Vec<f32>, Vec<f32>) {
        match self {
            Source::Main => audio::take_latest_stereo(n),
            Source::Own(ring) => take_latest(ring, n),
        }
    }
}

/// The captures started so far, so two cards that pick the same device share one.
#[derive(Default)]
pub struct Captures {
    started: Vec<(Spec, Ring)>,
}

impl Captures {
    pub fn source(&mut self, spec: Spec) -> Source {
        if spec.is_main() {
            return Source::Main;
        }
        if let Some((_, ring)) = self.started.iter().find(|(s, _)| *s == spec) {
            return Source::Own(ring.clone());
        }
        match spawn(spec.clone()) {
            Some(ring) => {
                self.started.push((spec, ring.clone()));
                Source::Own(ring)
            }
            None => Source::Main,
        }
    }
}

fn push(ring: &Ring, frames: impl Iterator<Item = (f32, f32)>) {
    let Ok(mut buf) = ring.lock() else { return };
    for f in frames {
        if buf.len() >= RING_CAPACITY {
            buf.pop_front();
        }
        buf.push_back(f);
    }
}

fn take_latest(ring: &Ring, n: usize) -> (Vec<f32>, Vec<f32>) {
    let mut left = vec![0f32; n];
    let mut right = vec![0f32; n];
    let Ok(buf) = ring.lock() else { return (left, right) };
    let take = buf.len().min(n);
    let skip = buf.len() - take;
    for (i, (l, r)) in buf.iter().skip(skip).enumerate() {
        left[n - take + i] = *l;
        right[n - take + i] = *r;
    }
    (left, right)
}

#[cfg(windows)]
fn spawn(spec: Spec) -> Option<Ring> {
    let ring: Ring = Arc::new(Mutex::new(VecDeque::with_capacity(RING_CAPACITY)));
    let ring_clone = ring.clone();
    let started = std::thread::Builder::new()
        .name("audio-capture-cards".into())
        .spawn(move || {
            if let Err(e) = wasapi_capture::run(&ring_clone, &spec) {
                eprintln!("Cards Spectrum audio capture stopped: {e:#}");
            }
        });
    match started {
        Ok(_) => Some(ring),
        Err(e) => {
            eprintln!("Cards Spectrum: could not start an audio capture ({e}); using the main one");
            None
        }
    }
}

#[cfg(not(windows))]
fn spawn(_spec: Spec) -> Option<Ring> {
    eprintln!("Cards Spectrum: picking a sound device is supported on Windows only; using the main capture");
    None
}

/// The same capture loop as `audio::windows_loopback`, but for a device picked by ID
/// (output = loopback, input = a normal recording) and keeping both channels.
#[cfg(windows)]
mod wasapi_capture {
    use super::{push, Kind, Ring, Spec, SAMPLE_RATE};
    use std::time::{Duration, Instant};
    use wasapi::*;

    /// Reconnects when the device goes away or (when following the default) changes.
    pub fn run(ring: &Ring, spec: &Spec) -> anyhow::Result<()> {
        initialize_mta().ok()?;
        loop {
            if let Err(e) = run_once(ring, spec) {
                eprintln!("Cards Spectrum WASAPI capture lost ({e:#}); reconnecting...");
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }

    fn run_once(ring: &Ring, spec: &Spec) -> anyhow::Result<()> {
        let enumerator = DeviceEnumerator::new()?;
        let direction = if spec.kind == Kind::Input { Direction::Capture } else { Direction::Render };
        let following_default = spec.id.is_none();
        let device = match spec.id.as_deref() {
            Some(encoded) => {
                let wanted = trofeo_lcd::audio_devices::decode_id(encoded)
                    .ok_or_else(|| anyhow::anyhow!("invalid encoded audio endpoint ID"))?;
                let devices = enumerator.get_device_collection(&direction)?;
                (0..devices.get_nbr_devices()?)
                    .find_map(|i| {
                        let d = devices.get_device_at_index(i).ok()?;
                        d.get_id().ok()?.eq_ignore_ascii_case(&wanted).then_some(d)
                    })
                    .ok_or_else(|| anyhow::anyhow!("selected audio device is not connected"))?
            }
            None => enumerator.get_default_device(&direction)?,
        };
        let opened_device_id = device.get_id().unwrap_or_default();
        eprintln!(
            "Cards Spectrum capture opened: kind={:?}, device={:?}",
            spec.kind,
            device.get_friendlyname().unwrap_or_default()
        );
        let mut audio_client = device.get_iaudioclient()?;
        let desired_format = WaveFormat::new(32, 32, &SampleType::Float, SAMPLE_RATE as usize, 2, None);
        let (_def_time, min_time) = audio_client.get_device_period()?;
        // Polling, not events: see `audio::windows_loopback` for why.
        let mode = StreamMode::PollingShared { autoconvert: true, buffer_duration_hns: min_time };
        // Capture on a Render device = loopback; on a Capture device = a normal recording.
        audio_client.initialize_client(&desired_format, &Direction::Capture, &mode)?;
        let capture_client = audio_client.get_audiocaptureclient()?;
        let blockalign = desired_format.get_blockalign() as usize;
        let mut byte_queue: std::collections::VecDeque<u8> = std::collections::VecDeque::new();
        audio_client.start_stream()?;

        let period_micros = (min_time as u64 / 10).max(1);
        let poll_interval = Duration::from_micros((period_micros / 2).max(2_000));
        let mut batch: Vec<(f32, f32)> = Vec::with_capacity(256);
        const GIVE_UP_AFTER: Duration = Duration::from_secs(5);
        const DEVICE_CHECK_INTERVAL: Duration = Duration::from_secs(1);
        let mut failing_since: Option<Instant> = None;
        let mut last_device_check = Instant::now();

        loop {
            if let Err(e) = capture_client.read_from_device_to_deque(&mut byte_queue) {
                let since = *failing_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= GIVE_UP_AFTER {
                    anyhow::bail!("no successful read in over {GIVE_UP_AFTER:?} (last error: {e})");
                }
                std::thread::sleep(poll_interval);
                continue;
            }
            failing_since = None;

            if following_default && last_device_check.elapsed() >= DEVICE_CHECK_INTERVAL {
                last_device_check = Instant::now();
                if let Ok(current_id) = enumerator.get_default_device(&direction).and_then(|d| d.get_id()) {
                    if !current_id.is_empty() && current_id != opened_device_id {
                        anyhow::bail!("default device changed (was {opened_device_id:?}, now {current_id:?})");
                    }
                }
            }

            batch.clear();
            while byte_queue.len() >= blockalign {
                let mut frame = [0u8; 32];
                let frame_len = blockalign.min(frame.len());
                for b in frame.iter_mut().take(frame_len) {
                    *b = byte_queue.pop_front().unwrap();
                }
                let channel = |ch: usize| {
                    let s = ch * 4;
                    if s + 4 <= frame_len { f32::from_le_bytes([frame[s], frame[s + 1], frame[s + 2], frame[s + 3]]) } else { 0.0 }
                };
                batch.push((channel(0), channel(1)));
            }
            if !batch.is_empty() {
                push(ring, batch.iter().copied());
            }
            std::thread::sleep(poll_interval);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_are_read_from_the_config_value() {
        assert_eq!(Spec::parse("output||mix"), Spec { kind: Kind::Output, id: None });
        assert_eq!(Spec::parse("input|0a0b|"), Spec { kind: Kind::Input, id: Some("0a0b".into()) });
        assert!(Spec::parse("output||").is_main());
        assert!(!Spec::parse("input||").is_main());
    }

    #[test]
    fn the_latest_frames_come_out_with_both_channels() {
        let ring: Ring = Arc::new(Mutex::new(VecDeque::new()));
        push(&ring, (0..10).map(|i| (i as f32, -(i as f32))));
        let (l, r) = take_latest(&ring, 4);
        assert_eq!(l, vec![6.0, 7.0, 8.0, 9.0]);
        assert_eq!(r, vec![-6.0, -7.0, -8.0, -9.0]);
        let (l, _) = take_latest(&ring, RING_CAPACITY + 5);
        assert_eq!(l[0], 0.0);
        assert_eq!(*l.last().unwrap(), 9.0);
    }
}
