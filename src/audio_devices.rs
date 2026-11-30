//! Lists the WASAPI sound devices for the device picker of the Spectrum cards (`cards` layout),
//! and encodes their endpoint IDs so they can be stored safely in trofeo.conf.
//!
//! Used by the settings editor (`config_editor`) and by `audio_cards.rs` in the main program.

/// Encodes an endpoint ID as hex, so it can be stored in trofeo.conf.
pub fn encode_id(id: &str) -> String {
    id.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

/// The reverse of [`encode_id`]; `None` when the text is not valid hex/UTF-8.
pub fn decode_id(encoded: &str) -> Option<String> {
    if encoded.is_empty() || encoded.len() % 2 != 0 {
        return None;
    }
    let bytes: Option<Vec<u8>> = encoded
        .as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok())
        .collect();
    String::from_utf8(bytes?).ok()
}

/// (friendly name, encoded id) of every playback device.
#[cfg(windows)]
pub fn available_outputs() -> Vec<(String, String)> {
    list(wasapi::Direction::Render)
}

/// (friendly name, encoded id) of every recording device (microphones, line in).
#[cfg(windows)]
pub fn available_inputs() -> Vec<(String, String)> {
    list(wasapi::Direction::Capture)
}

#[cfg(windows)]
fn list(direction: wasapi::Direction) -> Vec<(String, String)> {
    // In its own thread: COM is initialized there (MTA) without touching the caller's thread.
    std::thread::spawn(move || {
        use wasapi::*;
        if initialize_mta().is_err() {
            return Vec::new();
        }
        let Ok(e) = DeviceEnumerator::new() else { return Vec::new() };
        let Ok(c) = e.get_device_collection(&direction) else { return Vec::new() };
        (0..c.get_nbr_devices().unwrap_or(0))
            .filter_map(|i| {
                let d = c.get_device_at_index(i).ok()?;
                Some((d.get_friendlyname().ok()?, encode_id(&d.get_id().ok()?)))
            })
            .collect()
    })
    .join()
    .unwrap_or_default()
}

#[cfg(not(windows))]
pub fn available_outputs() -> Vec<(String, String)> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn available_inputs() -> Vec<(String, String)> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_survive_the_round_trip() {
        let id = "{0.0.0.00000000}.{a1b2-c3}";
        assert_eq!(decode_id(&encode_id(id)).as_deref(), Some(id));
        assert_eq!(decode_id(""), None);
        assert_eq!(decode_id("abc"), None);
        assert_eq!(decode_id("zz"), None);
    }
}
