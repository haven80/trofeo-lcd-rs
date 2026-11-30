//! The name of the processor and of the graphics card ("Ryzen 7 9800X3D", "RTX 5070 Ti"), found
//! by the program itself, for the screens that can show it (`show_cpu_name`, `show_gpu_name`) and
//! for the `{cpu_name}` / `{gpu_name}` texts of free layouts.
//!
//! The name is read once, on a thread of its own (the graphics card is asked from DXGI on Windows,
//! from `nvidia-smi` / `lspci` elsewhere), so a slow answer never holds the screen back: until it
//! is known nothing is added. `cpu_name` / `gpu_name` in the configuration replace what was found.

use crate::config::ConfigFile;
use std::sync::{OnceLock, RwLock};

/// How much of the name is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Style {
    /// `Ryzen 7 9800X3D`, `RTX 5070 Ti`
    #[default]
    Short,
    /// `AMD Ryzen 7 9800X3D`, `NVIDIA GeForce RTX 5070 Ti`
    Full,
    /// `9800X3D`, `RTX 5070 Ti` (the model alone, for the narrow places)
    Model,
}

impl Style {
    pub fn parse(s: &str) -> Option<Style> {
        match s.trim().to_ascii_lowercase().as_str() {
            "short" => Some(Style::Short),
            "full" => Some(Style::Full),
            "model" => Some(Style::Model),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Settings {
    show_cpu: bool,
    show_gpu: bool,
    cpu: Option<String>,
    gpu: Option<String>,
    style: Style,
}

static SETTINGS: RwLock<Settings> = RwLock::new(Settings { show_cpu: false, show_gpu: false, cpu: None, gpu: None, style: Style::Short });
static CPU_RAW: OnceLock<String> = OnceLock::new();
static GPU_RAW: OnceLock<String> = OnceLock::new();
static STARTED: std::sync::Once = std::sync::Once::new();

/// Reads the settings of the configuration file (called whenever it is loaded or reloaded).
pub fn configure(file: &ConfigFile) -> Result<(), String> {
    let s = parse(file)?;
    let wanted = s.show_cpu || s.show_gpu || s.cpu.is_some() || s.gpu.is_some();
    *SETTINGS.write().unwrap_or_else(|e| e.into_inner()) = s;
    if wanted {
        start();
    }
    Ok(())
}

fn parse(file: &ConfigFile) -> Result<Settings, String> {
    let flag = |key: &str| file.get_bool(key).map(|v| v.unwrap_or(false));
    let text = |key: &str| file.get(key).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    let style = match file.get("device_name_style").map(str::trim).filter(|v| !v.is_empty()) {
        None => Style::Short,
        Some(v) => Style::parse(v).ok_or_else(|| format!("device_name_style: `{v}` is not short, full or model"))?,
    };
    Ok(Settings { show_cpu: flag("show_cpu_name")?, show_gpu: flag("show_gpu_name")?, cpu: text("cpu_name"), gpu: text("gpu_name"), style })
}

fn label_of(base: &str, show: bool, name: Option<String>) -> String {
    match name {
        Some(n) if show => format!("{base} {n}"),
        _ => base.to_string(),
    }
}

/// Starts looking for the names, once, on a thread of its own.
pub fn start() {
    STARTED.call_once(|| {
        let _ = std::thread::Builder::new().name("device-names".into()).spawn(|| {
            let _ = CPU_RAW.set(detect_cpu());
            let _ = GPU_RAW.set(detect_gpu());
        });
    });
}

fn settings() -> Settings {
    SETTINGS.read().unwrap_or_else(|e| e.into_inner()).clone()
}

fn pick(raw: Option<&String>, own: Option<String>, style: Style, clean: fn(&str, Style) -> String) -> Option<String> {
    let name = match own {
        Some(o) => o,
        None => clean(raw?, style),
    };
    (!name.is_empty()).then_some(name)
}

/// The name of the processor, as the style asks (the one of the configuration file if there is one).
pub fn cpu_name() -> Option<String> {
    let s = settings();
    pick(CPU_RAW.get(), s.cpu, s.style, clean_cpu)
}

/// The name of the graphics card, as the style asks (the one of the configuration file if there is one).
pub fn gpu_name() -> Option<String> {
    let s = settings();
    pick(GPU_RAW.get(), s.gpu, s.style, clean_gpu)
}

/// `CPU` or, when the name is asked for and known, `CPU Ryzen 7 9800X3D`.
pub fn cpu_label(base: &str) -> String {
    let show = settings().show_cpu;
    label_of(base, show, if show { cpu_name() } else { None })
}

/// `GPU` or, when the name is asked for and known, `GPU RTX 5070 Ti`.
pub fn gpu_label(base: &str) -> String {
    let show = settings().show_gpu;
    label_of(base, show, if show { gpu_name() } else { None })
}

/// The `{...}` texts of free layouts.
pub fn placeholder(name: &str) -> Option<String> {
    match name {
        "cpu_name" => Some(cpu_name().unwrap_or_default()),
        "gpu_name" => Some(gpu_name().unwrap_or_default()),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------
// cleaning the names
// ---------------------------------------------------------------------------------------------

fn squeeze(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_marks(s: &str) -> String {
    let mut out = s.to_string();
    for m in ["(R)", "(r)", "(TM)", "(tm)", "®", "™"] {
        out = out.replace(m, "");
    }
    squeeze(&out)
}

/// Removes `prefix` (whatever its case) from the start of `s`, when it is followed by a space.
fn strip_word<'a>(s: &'a str, prefix: &str) -> &'a str {
    let n = prefix.len();
    match s.get(..n) {
        Some(head) if head.eq_ignore_ascii_case(prefix) && s[n..].starts_with(' ') => s[n..].trim_start(),
        _ => s,
    }
}

/// `13th Gen`, `12th Gen`, `1st Gen`, ... at the start.
fn strip_generation(s: &str) -> &str {
    let mut it = s.splitn(3, ' ');
    if let (Some(a), Some(b), Some(_)) = (it.next(), it.next(), it.next()) {
        let digits = a.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        let suffix = &a[digits.len()..];
        if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) && ["st", "nd", "rd", "th"].contains(&suffix) && b.eq_ignore_ascii_case("gen") {
            return s[a.len() + 1 + b.len()..].trim_start();
        }
    }
    s
}

/// Takes `, ` / ` @ 3.60GHz` / ` 8-Core Processor` / ` Processor` off the end.
fn strip_cpu_tail(s: &str) -> String {
    let mut s = s.split(" @ ").next().unwrap_or(s).trim().to_string();
    loop {
        let before = s.len();
        for tail in [" Processor", " CPU", " with Radeon Graphics", " w/ Radeon Graphics"] {
            if let Some(h) = s.strip_suffix(tail) {
                s = h.trim_end().to_string();
            }
        }
        // `8-Core`, `16-Core`, `Quad-Core`, `6-Core`
        if let Some(i) = s.rfind(' ') {
            let last = &s[i + 1..];
            let core = last.strip_suffix("-Core").or_else(|| last.strip_suffix("-core"));
            if core.is_some_and(|c| !c.is_empty()) {
                s = s[..i].trim_end().to_string();
            }
        }
        if s.len() == before {
            break;
        }
    }
    s
}

/// A processor: `AMD Ryzen 7 9800X3D 8-Core Processor` -> `Ryzen 7 9800X3D` (short) or `AMD Ryzen 7 9800X3D` (full).
pub fn clean_cpu(raw: &str, style: Style) -> String {
    let s = strip_marks(raw);
    let s = strip_generation(&s).to_string();
    let s = strip_cpu_tail(&s);
    match style {
        Style::Full => s,
        Style::Short | Style::Model => {
            let s = strip_word(&s, "AMD");
            let s = strip_word(s, "Intel");
            if style == Style::Short {
                return s.to_string();
            }
            // the model alone: `Ryzen 7 9800X3D` -> `9800X3D`, `Core Ultra 7 265K` -> `Ultra 7 265K`
            if let Some(i) = s.find("Ultra ") {
                return s[i..].to_string();
            }
            match s.rsplit(' ').next() {
                Some(last) if last.len() >= 4 && last.chars().any(|c| c.is_ascii_digit()) => last.to_string(),
                _ => s.to_string(),
            }
        }
    }
}

/// A graphics card: `NVIDIA GeForce RTX 5070 Ti` -> `RTX 5070 Ti` (short) or itself (full).
pub fn clean_gpu(raw: &str, style: Style) -> String {
    let mut s = strip_marks(raw);
    // `Corporation`, `Inc.` and the like, in case a vendor name was written out
    for junk in [" Corporation", ", Inc.", " Inc."] {
        s = s.replace(junk, "");
    }
    // "Graphics" at the end of a card with a number (`Arc A770 Graphics`)
    if let Some(h) = s.strip_suffix(" Graphics") {
        if h.chars().any(|c| c.is_ascii_digit()) {
            s = h.trim_end().to_string();
        }
    }
    if style == Style::Full {
        return s;
    }
    // (the model of a card is already what the short form gives)
    let mut t = s.as_str();
    t = strip_word(t, "NVIDIA");
    t = strip_word(t, "AMD");
    t = strip_word(t, "ATI");
    t = strip_word(t, "Intel");
    t = strip_word(t, "GeForce");
    // `Radeon RX 7900 XTX` -> `RX 7900 XTX`; `Radeon Graphics` and `Radeon Pro ...` keep the word
    if let Some(rest) = t.strip_prefix("Radeon ") {
        if ["RX ", "R9 ", "R7 ", "R5 ", "HD ", "VII", "Vega"].iter().any(|p| rest.starts_with(p)) {
            t = rest;
        }
    }
    t.to_string()
}

// ---------------------------------------------------------------------------------------------
// finding the names
// ---------------------------------------------------------------------------------------------

fn detect_cpu() -> String {
    use sysinfo::{CpuRefreshKind, RefreshKind, System};
    let sys = System::new_with_specifics(RefreshKind::new().with_cpu(CpuRefreshKind::new()));
    sys.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default()
}

#[cfg(windows)]
fn detect_gpu() -> String {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE};
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return String::new();
    };
    let mut best: Option<(usize, String)> = None;
    let mut i = 0;
    while let Ok(adapter) = unsafe { factory.EnumAdapters1(i) } {
        i += 1;
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else { continue };
        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            continue;
        }
        let end = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
        let name = String::from_utf16_lossy(&desc.Description[..end]);
        // the card with the most memory of its own is the one that matters (not the one in the processor)
        if best.as_ref().is_none_or(|(mem, _)| desc.DedicatedVideoMemory > *mem) {
            best = Some((desc.DedicatedVideoMemory, name));
        }
    }
    best.map(|(_, n)| n).unwrap_or_default()
}

#[cfg(not(windows))]
fn detect_gpu() -> String {
    use std::process::Command;
    if let Ok(o) = Command::new("nvidia-smi").args(["--query-gpu=name", "--format=csv,noheader"]).output() {
        if o.status.success() {
            if let Some(l) = String::from_utf8_lossy(&o.stdout).lines().map(str::trim).find(|l| !l.is_empty()) {
                return l.to_string();
            }
        }
    }
    if let Ok(o) = Command::new("lspci").arg("-mm").output() {
        if o.status.success() {
            return gpu_from_lspci(&String::from_utf8_lossy(&o.stdout)).unwrap_or_default();
        }
    }
    String::new()
}

/// The card from the output of `lspci -mm`: the line of a VGA / 3D / display controller whose device
/// name is `Navi 31 [Radeon RX 7900 XT/7900 XTX]` or `AD104 [GeForce RTX 4070]`.
#[cfg_attr(windows, allow(dead_code))]
fn gpu_from_lspci(text: &str) -> Option<String> {
    for line in text.lines() {
        let fields: Vec<&str> = line.split('"').collect();
        // 00:02.0 "VGA compatible controller" "Intel Corporation" "Device name" ...
        if fields.len() < 6 {
            continue;
        }
        let class = fields[1];
        if !(class.contains("VGA") || class.contains("3D controller") || class.contains("Display controller")) {
            continue;
        }
        let vendor = fields[3];
        let device = fields[5];
        let vendor = if vendor.contains("NVIDIA") {
            "NVIDIA"
        } else if vendor.contains("AMD") || vendor.contains("ATI") {
            "AMD"
        } else if vendor.contains("Intel") {
            "Intel"
        } else {
            vendor
        };
        let model = match (device.find('['), device.rfind(']')) {
            (Some(a), Some(b)) if b > a => &device[a + 1..b],
            _ => device,
        };
        // `Radeon RX 7900 XT/7900 XTX`: the first of the names
        let model = model.split('/').next().unwrap_or(model);
        return Some(format!("{vendor} {model}"));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_processor_is_named_without_the_noise() {
        let cases = [
            ("AMD Ryzen 7 9800X3D 8-Core Processor", "Ryzen 7 9800X3D", "AMD Ryzen 7 9800X3D"),
            ("AMD Ryzen 9 7950X 16-Core Processor", "Ryzen 9 7950X", "AMD Ryzen 9 7950X"),
            ("13th Gen Intel(R) Core(TM) i7-13700K", "Core i7-13700K", "Intel Core i7-13700K"),
            ("Intel(R) Core(TM) i9-9900K CPU @ 3.60GHz", "Core i9-9900K", "Intel Core i9-9900K"),
            ("Intel(R) Core(TM) Ultra 7 265K", "Core Ultra 7 265K", "Intel Core Ultra 7 265K"),
            ("AMD EPYC 7742 64-Core Processor", "EPYC 7742", "AMD EPYC 7742"),
            ("AMD Ryzen 5 5600G with Radeon Graphics", "Ryzen 5 5600G", "AMD Ryzen 5 5600G"),
        ];
        for (raw, short, full) in cases {
            assert_eq!(clean_cpu(raw, Style::Short), short, "{raw}");
            assert_eq!(clean_cpu(raw, Style::Full), full, "{raw}");
        }
    }

    #[test]
    fn the_model_alone_is_for_the_narrow_places() {
        for (raw, model) in [
            ("AMD Ryzen 7 9800X3D 8-Core Processor", "9800X3D"),
            ("13th Gen Intel(R) Core(TM) i7-13700K", "i7-13700K"),
            ("Intel(R) Core(TM) Ultra 7 265K", "Ultra 7 265K"),
            ("AMD EPYC 7742 64-Core Processor", "7742"),
        ] {
            assert_eq!(clean_cpu(raw, Style::Model), model, "{raw}");
        }
        assert_eq!(clean_gpu("NVIDIA GeForce RTX 5070 Ti", Style::Model), "RTX 5070 Ti");
    }

    #[test]
    fn a_graphics_card_is_named_by_its_model() {
        let cases = [
            ("NVIDIA GeForce RTX 5070 Ti", "RTX 5070 Ti", "NVIDIA GeForce RTX 5070 Ti"),
            ("NVIDIA GeForce GTX 1080", "GTX 1080", "NVIDIA GeForce GTX 1080"),
            ("AMD Radeon RX 7900 XTX", "RX 7900 XTX", "AMD Radeon RX 7900 XTX"),
            ("AMD Radeon(TM) Graphics", "Radeon Graphics", "AMD Radeon Graphics"),
            ("Intel(R) Arc(TM) A770 Graphics", "Arc A770", "Intel Arc A770"),
            ("Intel(R) UHD Graphics 770", "UHD Graphics 770", "Intel UHD Graphics 770"),
        ];
        for (raw, short, full) in cases {
            assert_eq!(clean_gpu(raw, Style::Short), short, "{raw}");
            assert_eq!(clean_gpu(raw, Style::Full), full, "{raw}");
        }
    }

    #[test]
    fn the_card_is_found_in_the_output_of_lspci() {
        let out = "00:00.0 \"Host bridge\" \"Advanced Micro Devices, Inc. [AMD]\" \"Root Complex\" -p00 \"X\" \"Y\"\n\
                   0a:00.0 \"VGA compatible controller\" \"NVIDIA Corporation\" \"AD104 [GeForce RTX 4070]\" -ra1 \"Micro-Star\" \"Z\"\n";
        assert_eq!(gpu_from_lspci(out).as_deref(), Some("NVIDIA GeForce RTX 4070"));
        let amd = "03:00.0 \"VGA compatible controller\" \"Advanced Micro Devices, Inc. [AMD/ATI]\" \"Navi 31 [Radeon RX 7900 XT/7900 XTX]\" -rc8 \"A\" \"B\"\n";
        assert_eq!(gpu_from_lspci(amd).as_deref(), Some("AMD Radeon RX 7900 XT"));
        assert_eq!(gpu_from_lspci("nothing here"), None);
    }

    #[test]
    fn the_settings_come_from_the_configuration_file() {
        let s = parse(&ConfigFile::parse_raw_for_tests("show_cpu_name = true\ncpu_name = My CPU\ndevice_name_style = full\n")).unwrap();
        assert!(s.show_cpu && !s.show_gpu);
        assert_eq!(s.cpu.as_deref(), Some("My CPU"));
        assert_eq!(s.gpu, None);
        assert_eq!(s.style, Style::Full);
        let none = parse(&ConfigFile::parse_raw_for_tests("")).unwrap();
        assert!(!none.show_cpu && !none.show_gpu && none.cpu.is_none() && none.style == Style::Short);
        assert!(parse(&ConfigFile::parse_raw_for_tests("device_name_style = tiny\n")).is_err());
        assert!(parse(&ConfigFile::parse_raw_for_tests("show_gpu_name = maybe\n")).is_err());
    }

    #[test]
    fn the_name_is_added_to_the_label_only_when_asked_for() {
        assert_eq!(label_of("CPU", true, Some("Ryzen 7 9800X3D".into())), "CPU Ryzen 7 9800X3D");
        assert_eq!(label_of("CPU", false, Some("Ryzen 7 9800X3D".into())), "CPU");
        assert_eq!(label_of("GPU", true, None), "GPU", "not known yet: nothing is added");
    }
}
