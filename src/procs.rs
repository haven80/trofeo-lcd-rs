//! The programs that use the most processor and memory, for the `top_cpu` and `top_ram` panels
//! of the dash layouts and the `procs` element of the free layouts.
//!
//! Reading every process is not free (a few milliseconds on Windows), so it is done by a thread
//! of its own, named `top-procs`, and only while a screen asks for it: when no screen has asked
//! for 20 seconds the thread does nothing. The programs are added up by name by default (a
//! browser is dozens of processes, and would fill the list alone), the idle process is left out,
//! and the screen only copies the last result.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// What the list is sorted by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Cpu,
    Ram,
}

/// One program (or one process, with `top_group = false`).
#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    /// Name without `.exe`.
    pub name: String,
    /// Processor use, in % of one core (the sum, for a group; it can pass 100).
    pub cpu: f32,
    /// Memory in use, in MB (the working set on Windows).
    pub mem_mb: u64,
    /// How many processes are in it.
    pub count: u32,
}

/// The options of the lists (`top_*` in the configuration).
#[derive(Clone, PartialEq, Debug)]
pub struct Options {
    /// Seconds between two readings (1-30).
    pub interval: u32,
    /// Add the processes of the same name up.
    pub group: bool,
    /// Names (lower case, without `.exe`) that are left out (the idle process always is).
    pub exclude: Vec<String>,
    /// CPU in % of one core instead of % of the whole processor.
    pub per_core: bool,
    /// Show "PROGRAM 1", "PROGRAM 2" ... instead of the names (for a screen shown on video).
    pub hide_names: bool,
    /// How many rows (1-10).
    pub count: u32,
}

impl Default for Options {
    fn default() -> Self {
        Options { interval: 2, group: true, exclude: Vec::new(), per_core: false, hide_names: false, count: 5 }
    }
}

/// Never listed: it is the time nobody used, not a program.
fn is_idle(lower_name: &str) -> bool {
    matches!(lower_name, "system idle process" | "idle")
}

/// `top_exclude`: names separated by commas, in any case, with or without `.exe`.
pub fn parse_exclude(text: &str) -> Vec<String> {
    text.split(',').map(|s| clean_name(s).to_lowercase()).filter(|s| !s.is_empty()).collect()
}

/// `chrome.exe` -> `chrome`.
pub fn clean_name(name: &str) -> String {
    let n = name.trim();
    let lower = n.to_ascii_lowercase();
    if lower.ends_with(".exe") {
        n[..n.len() - 4].to_string()
    } else {
        n.to_string()
    }
}

impl Row {
    /// The processor use as it is shown: % of the whole processor, or of one core.
    pub fn cpu_shown(&self, cores: f32, per_core: bool) -> f32 {
        if per_core {
            self.cpu
        } else {
            self.cpu / cores.max(1.0)
        }
    }

    /// The name as it is shown (`hide_names` replaces it with "PROGRAM n").
    pub fn label(&self, index: usize, hide: bool) -> String {
        if hide {
            format!("PROGRAM {}", index + 1)
        } else {
            self.name.clone()
        }
    }
}

/// The last reading: every program, not sorted.
#[derive(Clone, Default)]
struct Snapshot {
    rows: Vec<Row>,
    total_mb: u64,
}

struct Shared {
    snap: Arc<Snapshot>,
    asked: Option<Instant>,
    opts: Options,
}

static SHARED: Mutex<Option<Shared>> = Mutex::new(None);
static STARTED: AtomicBool = AtomicBool::new(false);
static SAMPLE: AtomicBool = AtomicBool::new(false);

/// The preview (`--preview-png`) shows made-up programs and reads nothing.
pub fn use_sample_data() {
    SAMPLE.store(true, Relaxed);
}

/// Seven programs, as a 16-thread computer with 32 GB might show them.
fn sample() -> (Vec<Row>, u64) {
    let r = |name: &str, cpu: f32, mem_mb: u64, count: u32| Row { name: name.to_string(), cpu, mem_mb, count };
    (
        vec![
            r("game", 320.0, 6100, 1),
            r("chrome", 180.0, 2400, 14),
            r("obs64", 90.0, 1100, 1),
            r("Code", 60.0, 1800, 9),
            r("discord", 40.0, 900, 6),
            r("spotify", 20.0, 700, 5),
            r("explorer", 10.0, 400, 1),
        ],
        32768,
    )
}

/// A list as a screen draws it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct View {
    pub rows: Vec<Row>,
    /// Memory of the computer, in MB (for the bars of the memory list).
    pub total_mb: u64,
    /// Logical processors (for the CPU in % of the whole processor).
    pub cores: f32,
}

/// Number of logical processors.
pub fn cores() -> f32 {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f32
}

/// Adds the processes up (by name, when asked), leaves out the excluded ones.
fn build(raw: Vec<(String, f32, u64)>, opts: &Options) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut at: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (name, cpu, mem) in raw {
        let name = clean_name(&name);
        if name.is_empty() {
            continue;
        }
        let key = name.to_lowercase();
        if is_idle(&key) || opts.exclude.contains(&key) {
            continue;
        }
        let cpu = if cpu.is_finite() { cpu.max(0.0) } else { 0.0 };
        if opts.group {
            if let Some(&i) = at.get(&key) {
                rows[i].cpu += cpu;
                rows[i].mem_mb += mem;
                rows[i].count += 1;
                continue;
            }
            at.insert(key, rows.len());
        }
        rows.push(Row { name, cpu, mem_mb: mem, count: 1 });
    }
    rows
}

/// The `n` first rows by `sort` (a tie goes to the other value, then to the name).
fn select(rows: &[Row], sort: Sort, n: usize) -> Vec<Row> {
    let mut v: Vec<Row> = rows.to_vec();
    v.sort_by(|a, b| {
        let by = match sort {
            Sort::Cpu => b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal).then(b.mem_mb.cmp(&a.mem_mb)),
            Sort::Ram => b.mem_mb.cmp(&a.mem_mb).then(b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal)),
        };
        by.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    v.truncate(n);
    v
}

/// The programs that use the most. Asking keeps the reading going (and starts it the first
/// time); the first answer after a pause is empty for a second or so.
pub fn top(sort: Sort, opts: &Options, n: usize) -> View {
    if SAMPLE.load(Relaxed) {
        let (rows, total_mb) = sample();
        return View { rows: select(&rows, sort, n.clamp(1, 10)), total_mb, cores: 16.0 };
    }
    let snap = {
        let mut g = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        let sh = g.get_or_insert_with(|| Shared { snap: Arc::new(Snapshot::default()), asked: None, opts: opts.clone() });
        sh.asked = Some(Instant::now());
        if sh.opts != *opts {
            sh.opts = opts.clone();
        }
        sh.snap.clone()
    };
    start_thread();
    View { rows: select(&snap.rows, sort, n.clamp(1, 10)), total_mb: snap.total_mb, cores: cores() }
}

/// For a test or a preview: the list of this moment, read now (two readings, half a second apart).
pub fn read_now(opts: &Options) -> (Vec<Row>, u64) {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes();
    std::thread::sleep(Duration::from_millis(600));
    sys.refresh_processes();
    sys.refresh_memory();
    (build(raw_of(&sys), opts), sys.total_memory() / (1024 * 1024))
}

fn raw_of(sys: &sysinfo::System) -> Vec<(String, f32, u64)> {
    sys.processes().values().map(|p| (p.name().to_string(), p.cpu_usage(), p.memory() / (1024 * 1024))).collect()
}

fn start_thread() {
    if STARTED.swap(true, Relaxed) {
        return;
    }
    crate::perflog::spawn("top-procs", || {
        let mut sys = sysinfo::System::new();
        let mut primed = false;
        loop {
            let (asked, opts) = {
                let g = SHARED.lock().unwrap_or_else(|e| e.into_inner());
                match g.as_ref() {
                    Some(s) => (s.asked, s.opts.clone()),
                    None => (None, Options::default()),
                }
            };
            if asked.map_or(true, |t| t.elapsed() > Duration::from_secs(20)) {
                // nobody is looking: do nothing, and read twice again when somebody does (the
                // processor use is the change since the last reading)
                primed = false;
                std::thread::sleep(Duration::from_millis(500));
                continue;
            }
            if !primed {
                sys.refresh_processes();
                std::thread::sleep(Duration::from_millis(700));
                primed = true;
            }
            sys.refresh_processes();
            sys.refresh_memory();
            let snap = Snapshot { rows: build(raw_of(&sys), &opts), total_mb: sys.total_memory() / (1024 * 1024) };
            if let Some(s) = SHARED.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                s.snap = Arc::new(snap);
            }
            // in slices, so that a shorter interval or the end of the asking is seen quickly
            let until = Instant::now() + Duration::from_secs(opts.interval.clamp(1, 30) as u64);
            while Instant::now() < until {
                std::thread::sleep(Duration::from_millis(200));
            }
        }
    });
}

/// `1234` MB -> `("1.2", "GB")`, `640` -> `("640", "MB")`.
pub fn mem_parts(mb: u64) -> (String, &'static str) {
    if mb >= 1024 {
        (format!("{:.1}", mb as f64 / 1024.0), "GB")
    } else {
        (mb.to_string(), "MB")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw() -> Vec<(String, f32, u64)> {
        vec![
            ("chrome.exe".into(), 30.0, 400),
            ("Chrome.exe".into(), 50.0, 600),
            ("System Idle Process".into(), 1500.0, 0),
            ("game.exe".into(), 120.0, 3000),
            ("idle".into(), 10.0, 0),
            ("svchost.exe".into(), 1.0, 20),
            ("svchost.exe".into(), 2.0, 30),
        ]
    }

    #[test]
    fn processes_of_the_same_name_are_added_up_and_the_idle_one_is_left_out() {
        let rows = build(raw(), &Options::default());
        assert!(rows.iter().all(|r| !r.name.to_lowercase().contains("idle")));
        let chrome = rows.iter().find(|r| r.name == "chrome").unwrap();
        assert_eq!((chrome.cpu, chrome.mem_mb, chrome.count), (80.0, 1000, 2));
        assert_eq!(rows.len(), 3);
        // without grouping, each process is a row of its own
        let single = build(raw(), &Options { group: false, ..Options::default() });
        assert_eq!(single.len(), 5);
    }

    #[test]
    fn the_list_is_sorted_by_cpu_or_by_memory() {
        let rows = build(raw(), &Options::default());
        let by_cpu: Vec<_> = select(&rows, Sort::Cpu, 2).into_iter().map(|r| r.name).collect();
        assert_eq!(by_cpu, ["game", "chrome"]);
        let by_ram: Vec<_> = select(&rows, Sort::Ram, 2).into_iter().map(|r| r.name).collect();
        assert_eq!(by_ram, ["game", "chrome"]);
        assert_eq!(select(&rows, Sort::Ram, 99).len(), 3);
    }

    #[test]
    fn the_exclude_list_and_the_shown_values_follow_the_options() {
        assert_eq!(parse_exclude(" Chrome.EXE , ,svchost"), ["chrome", "svchost"]);
        let rows = build(raw(), &Options { exclude: parse_exclude("chrome, svchost"), ..Options::default() });
        assert_eq!(rows.len(), 1);
        let game = &rows[0];
        assert_eq!(game.cpu_shown(8.0, false), 15.0);
        assert_eq!(game.cpu_shown(8.0, true), 120.0);
        assert_eq!(game.label(0, false), "game");
        assert_eq!(game.label(2, true), "PROGRAM 3");
        assert_eq!(mem_parts(640), ("640".to_string(), "MB"));
        assert_eq!(mem_parts(1536), ("1.5".to_string(), "GB"));
    }

    #[test]
    fn a_real_reading_sees_this_program() {
        let (rows, total) = read_now(&Options::default());
        assert!(!rows.is_empty() && total > 0);
        assert!(rows.iter().any(|r| r.mem_mb > 0));
    }

    #[test]
    fn asking_starts_the_reading_and_the_answer_has_at_most_n_rows() {
        let v = top(Sort::Ram, &Options::default(), 3);
        assert!(v.rows.len() <= 3 && v.cores >= 1.0);
        std::thread::sleep(Duration::from_millis(2500));
        let v = top(Sort::Ram, &Options::default(), 3);
        assert!(!v.rows.is_empty(), "the thread has read the processes by now");
        assert!(v.rows.windows(2).all(|w| w[0].mem_mb >= w[1].mem_mb));
    }
}
