//! `perf_log = true` (3.10.0): once a minute, a line in a text file about where the time of
//! the program went in that minute, to find out what made the processor busy.
//!
//! Off (the default), nothing is measured and nothing is written: the only cost is the read of
//! one flag. On, each piece of the loop (the audio, the sensors, the drawing, the USB write and
//! the callback of the FPS monitor) is timed with the system clock, which costs a few
//! microseconds a frame, and a line is added every 60 seconds with the average and the longest
//! time of each, the frames a second, the screen that was shown, and the share of the processor
//! and the memory used by this program.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The pieces of work that are timed.
#[derive(Clone, Copy)]
pub enum Slot {
    Audio = 0,
    Sensors = 1,
    Draw = 2,
    Send = 3,
    /// The callback of the FPS monitor (Windows events about the games' frames).
    Etw = 4,
}

const N: usize = 5;
const NAMES: [&str; N] = ["audio", "sensors", "draw", "usb", "fps-events"];

static ON: AtomicBool = AtomicBool::new(false);
static FRAMES: AtomicU64 = AtomicU64::new(0);
/// Seconds between two lines (60; the test shortens it).
static PERIOD_SECS: AtomicU64 = AtomicU64::new(60);
macro_rules! zeros {
    () => {
        [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)]
    };
}
static COUNT: [AtomicU64; N] = zeros!();
static TOTAL_US: [AtomicU64; N] = zeros!();
static MAX_US: [AtomicU64; N] = zeros!();

struct State {
    path: std::path::PathBuf,
    since: Instant,
    sys: sysinfo::System,
    pid: sysinfo::Pid,
    screens: Vec<(String, u64)>,
    target_fps: u32,
    /// The processor time of each thread (seconds) at the last line.
    threads: std::collections::HashMap<u64, (String, f64)>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// A thread with a name (`perf_log` lists the busiest threads of a busy minute by name).
pub fn spawn<F, T>(name: &str, f: F) -> std::thread::JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    std::thread::Builder::new().name(name.to_string()).spawn(f).expect("could not start a thread")
}

/// Is the log on? (One flag read.)
pub fn enabled() -> bool {
    ON.load(Relaxed)
}

/// Starts a timing (nothing when the log is off).
#[inline]
pub fn start() -> Option<Instant> {
    if ON.load(Relaxed) {
        Some(Instant::now())
    } else {
        None
    }
}

/// Ends a timing started with [`start`].
#[inline]
pub fn stop(slot: Slot, started: Option<Instant>) {
    if let Some(t) = started {
        let us = t.elapsed().as_micros() as u64;
        let i = slot as usize;
        COUNT[i].fetch_add(1, Relaxed);
        TOTAL_US[i].fetch_add(us, Relaxed);
        MAX_US[i].fetch_max(us, Relaxed);
    }
}

/// Turns the log on (writing to `path`, after a first line `header`) or off.
pub fn configure(on: Option<(std::path::PathBuf, String)>) {
    let Ok(mut st) = STATE.lock() else { return };
    match on {
        None => {
            ON.store(false, Relaxed);
            *st = None;
        }
        Some((path, header)) => {
            if st.is_some() {
                return;
            }
            let pid = sysinfo::Pid::from_u32(std::process::id());
            let mut sys = sysinfo::System::new();
            sys.refresh_process(pid); // the first reading is only the starting point
            reset();
            append(&path, &format!("{}  perf_log on. {header}", crate::screens::stamp()));
            let threads = thread_times().into_iter().map(|(id, n, s)| (id, (n, s))).collect();
            *st = Some(State { path, since: Instant::now(), sys, pid, screens: Vec::new(), target_fps: 0, threads });
            ON.store(true, Relaxed);
        }
    }
}

fn reset() {
    FRAMES.store(0, Relaxed);
    for i in 0..N {
        COUNT[i].store(0, Relaxed);
        TOTAL_US[i].store(0, Relaxed);
        MAX_US[i].store(0, Relaxed);
    }
}

/// Once a frame: counts it, and once a minute writes the line.
pub fn tick(screen: &str, target_fps: u32) {
    if !ON.load(Relaxed) {
        return;
    }
    FRAMES.fetch_add(1, Relaxed);
    let Ok(mut guard) = STATE.lock() else { return };
    let Some(st) = guard.as_mut() else { return };
    st.target_fps = target_fps;
    match st.screens.iter_mut().find(|(n, _)| n == screen) {
        Some((_, c)) => *c += 1,
        None => st.screens.push((screen.to_string(), 1)),
    }
    if st.since.elapsed() < Duration::from_secs(PERIOD_SECS.load(Relaxed)) {
        return;
    }
    let secs = st.since.elapsed().as_secs_f32().max(1.0);
    st.sys.refresh_process(st.pid);
    let (cpu, mem_mb) = st.sys.process(st.pid).map(|p| (p.cpu_usage(), p.memory() / 1024 / 1024)).unwrap_or((0.0, 0));
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f32;
    let frames = FRAMES.load(Relaxed);
    let mut line = format!(
        "{}  screen {} | {:.1} frames/s (aim {}) | processor {:.1}% of the PC ({:.0}% of one core) | memory {} MB |",
        crate::screens::stamp(),
        st.screens.iter().map(|(n, c)| format!("{n} {}%", c * 100 / frames.max(1))).collect::<Vec<_>>().join(", "),
        frames as f32 / secs,
        st.target_fps,
        cpu / cores,
        cpu,
        mem_mb,
    );
    for i in 0..N {
        let c = COUNT[i].load(Relaxed);
        if c == 0 {
            continue;
        }
        let total = TOTAL_US[i].load(Relaxed) as f32 / 1000.0;
        line.push_str(&format!(" {} avg {:.2} ms, max {:.1} ms, {} times, {:.0} ms in all;", NAMES[i], total / c as f32, MAX_US[i].load(Relaxed) as f32 / 1000.0, c, total));
    }
    // which threads used the processor in this minute (the whole program, not only the loop)
    let now: std::collections::HashMap<u64, (String, f64)> = thread_times().into_iter().map(|(id, n, s)| (id, (n, s))).collect();
    let mut used: Vec<(String, f64)> = now
        .iter()
        .map(|(id, (name, secs))| (name.clone(), (secs - st.threads.get(id).map_or(0.0, |(_, s)| *s)) as f64))
        .filter(|(_, d)| *d / secs as f64 >= 0.02)
        .collect();
    used.sort_by(|a, b| b.1.total_cmp(&a.1));
    if !used.is_empty() {
        line.push_str(&format!(
            " threads: {};",
            used.iter().take(6).map(|(n, d)| format!("{n} {:.0}% of one core", d / secs as f64 * 100.0)).collect::<Vec<_>>().join(", ")
        ));
    }
    st.threads = now;
    if cpu / cores >= 5.0 {
        line.push_str("  <-- busy minute");
    }
    append(&st.path, &line);
    st.since = Instant::now();
    st.screens.clear();
    reset();
}

/// The processor time (seconds) used so far by each thread of the program: (id, name, seconds).
#[cfg(target_os = "linux")]
fn thread_times() -> Vec<(u64, String, f64)> {
    let mut v = Vec::new();
    let Ok(dir) = std::fs::read_dir("/proc/self/task") else { return v };
    for e in dir.flatten() {
        let Ok(id) = e.file_name().to_string_lossy().parse::<u64>() else { continue };
        let base = e.path();
        let name = std::fs::read_to_string(base.join("comm")).map(|s| s.trim().to_string()).unwrap_or_default();
        let Ok(stat) = std::fs::read_to_string(base.join("stat")) else { continue };
        // after the name in brackets: state ... utime (field 14) stime (field 15), in 1/100 s
        let Some(rest) = stat.rsplit_once(')').map(|(_, r)| r) else { continue };
        let f: Vec<&str> = rest.split_whitespace().collect();
        let (Some(u), Some(s)) = (f.get(11).and_then(|x| x.parse::<f64>().ok()), f.get(12).and_then(|x| x.parse::<f64>().ok())) else { continue };
        v.push((id, if name.is_empty() { format!("thread {id}") } else { name }, (u + s) / 100.0));
    }
    v
}

#[cfg(windows)]
fn thread_times() -> Vec<(u64, String, f64)> {
    use windows::Win32::Foundation::{CloseHandle, FILETIME, HLOCAL, LocalFree};
    use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32};
    use windows::Win32::System::Threading::{GetThreadDescription, GetThreadTimes, OpenThread, THREAD_QUERY_LIMITED_INFORMATION};
    let mut v = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) else { return v };
        let pid = std::process::id();
        let mut e = THREADENTRY32 { dwSize: std::mem::size_of::<THREADENTRY32>() as u32, ..Default::default() };
        let mut ok = Thread32First(snap, &mut e).is_ok();
        while ok {
            if e.th32OwnerProcessID == pid {
                if let Ok(h) = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, false, e.th32ThreadID) {
                    let (mut c, mut x, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
                    if GetThreadTimes(h, &mut c, &mut x, &mut k, &mut u).is_ok() {
                        let secs = |t: FILETIME| (((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64) as f64 / 10_000_000.0;
                        let name = match GetThreadDescription(h) {
                            Ok(p) if !p.is_null() => {
                                let n = p.to_string().unwrap_or_default();
                                let _ = LocalFree(HLOCAL(p.0 as *mut _));
                                n
                            }
                            _ => String::new(),
                        };
                        let name = if name.is_empty() { format!("thread {}", e.th32ThreadID) } else { name };
                        v.push((e.th32ThreadID as u64, name, secs(k) + secs(u)));
                    }
                    let _ = CloseHandle(h);
                }
            }
            ok = Thread32Next(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    v
}

#[cfg(not(any(target_os = "linux", windows)))]
fn thread_times() -> Vec<(u64, String, f64)> {
    Vec::new()
}

/// Adds a line to the file; a file past 1 MB is renamed `.old` (the one before it is dropped).
fn append(path: &std::path::Path, line: &str) {
    use std::io::Write;
    if std::fs::metadata(path).map(|m| m.len() > 1_000_000).unwrap_or(false) {
        let _ = std::fs::rename(path, path.with_extension("old"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}\r");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_it_measures_nothing_and_on_it_writes_a_line() {
        // (the only test that turns it on)
        assert!(!enabled() && start().is_none());
        stop(Slot::Draw, None);
        assert_eq!(COUNT[Slot::Draw as usize].load(Relaxed), 0);

        let dir = std::env::temp_dir().join(format!("trofeo-perf-line-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("perf.txt");
        PERIOD_SECS.store(0, Relaxed);
        configure(Some((p.clone(), "header".into())));
        assert!(enabled());
        let t = start();
        std::thread::sleep(Duration::from_millis(3));
        stop(Slot::Draw, t);
        tick("default", 2);
        configure(None);
        assert!(!enabled());
        let text = std::fs::read_to_string(&p).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "{text}");
        assert!(lines[0].contains("perf_log on") && lines[0].contains("header"));
        assert!(lines[1].contains("screen default 100%") && lines[1].contains("draw avg") && lines[1].contains("(aim 2)"), "{}", lines[1]);
        PERIOD_SECS.store(60, Relaxed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_threads_of_the_program_are_listed_by_name_with_their_time() {
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let s2 = stop.clone();
        let h = spawn("burner", move || {
            let mut x = 1u64;
            while !s2.load(Relaxed) {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                std::hint::black_box(x);
            }
        });
        let before = thread_times();
        std::thread::sleep(Duration::from_millis(400));
        let after = thread_times();
        stop.store(true, Relaxed);
        h.join().unwrap();
        let used = |v: &Vec<(u64, String, f64)>| v.iter().find(|t| t.1 == "burner").map(|t| t.2).unwrap_or(0.0);
        assert!(used(&after) - used(&before) > 0.1, "{before:?} {after:?}");
    }

    #[test]
    fn the_file_does_not_grow_for_ever() {
        let dir = std::env::temp_dir().join(format!("trofeo-perf-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("perf.txt");
        std::fs::write(&p, vec![b'x'; 1_000_100]).unwrap();
        append(&p, "new");
        assert!(std::fs::metadata(&p).unwrap().len() < 100);
        assert!(p.with_extension("old").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
