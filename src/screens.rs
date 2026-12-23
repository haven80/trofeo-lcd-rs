//! Two or more screens: one copy of the program for each screen, each with a configuration
//! file of its own.
//!
//! The files of a set are named after the first one: `trofeo.conf` is screen 1 and
//! `trofeo-screen2.conf`, `trofeo-screen3.conf`, ... are the others, next to it. Each of them says
//! which screen it drives with `lcd_index` (screen 1 = `0`, screen 2 = `1`, ...). The first copy
//! starts the others by itself (`start_other_screens`, on by default: it changes nothing when
//! there is no `-screenN` file), and on Windows they end together with it. The settings editor
//! creates and edits the files of the set.

use std::path::{Path, PathBuf};

/// The most screens of a set.
pub const MAX_SCREENS: usize = 8;

fn parts(path: &Path) -> (String, String) {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("trofeo").to_string();
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("conf").to_string();
    (stem, ext)
}

/// Which file of a set `path` is: (the first file, its screen number). A file that is not named
/// `<name>-screenN` (N from 2) is the first file of its own set, screen 1.
pub fn split(path: &Path) -> (PathBuf, usize) {
    let (stem, ext) = parts(path);
    if let Some((head, tail)) = stem.rsplit_once("-screen") {
        if let Ok(n) = tail.parse::<usize>() {
            if (2..=MAX_SCREENS).contains(&n) && !head.is_empty() {
                return (path.with_file_name(format!("{head}.{ext}")), n);
            }
        }
    }
    (path.to_path_buf(), 1)
}

/// The configuration file of screen `n` of the set whose first file is `base`.
pub fn screen_path(base: &Path, n: usize) -> PathBuf {
    let base = split(base).0;
    if n <= 1 {
        return base;
    }
    let (stem, ext) = parts(&base);
    base.with_file_name(format!("{stem}-screen{n}.{ext}"))
}

/// The screens of the set: screen 1 (always, even if its file is not there yet) and every
/// `-screenN` file that exists, by number.
pub fn list(base: &Path) -> Vec<(usize, PathBuf)> {
    let base = split(base).0;
    let mut out = vec![(1, base.clone())];
    for n in 2..=MAX_SCREENS {
        let p = screen_path(&base, n);
        if p.is_file() {
            out.push((n, p));
        }
    }
    out
}

/// The number for a screen that is about to be added: the first one without a file.
pub fn next_free(base: &Path) -> Option<usize> {
    let base = split(base).0;
    (2..=MAX_SCREENS).find(|&n| !screen_path(&base, n).exists())
}

/// The time, for the lines of a log: `2026-12-02 21:20:21`.
pub fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// How often the copies are looked at, and how long to wait before one that ended is started again.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// Between two looks at the copies.
    pub tick: std::time::Duration,
    /// Before the first new start of a copy that ended; it doubles for a copy that keeps ending soon.
    pub restart_after: std::time::Duration,
    /// The longest wait.
    pub max_wait: std::time::Duration,
    /// A copy that ran this long is not counted as failing.
    pub healthy_after: std::time::Duration,
    /// Before each copy is first started, so that the screens do not all start at once.
    pub stagger: std::time::Duration,
}

impl Default for Timing {
    fn default() -> Timing {
        use std::time::Duration;
        Timing { tick: Duration::from_secs(2), restart_after: Duration::from_secs(5), max_wait: Duration::from_secs(60), healthy_after: Duration::from_secs(30), stagger: Duration::from_secs(3) }
    }
}

struct Slot {
    n: usize,
    file: PathBuf,
    child: Option<std::process::Child>,
    started: std::time::Instant,
    /// Copies in a row that ended soon after they started.
    quick_ends: u32,
    next_start: std::time::Instant,
}

struct Shared {
    exe: PathBuf,
    slots: std::sync::Mutex<Vec<Slot>>,
    stop: std::sync::atomic::AtomicBool,
    restarts: std::sync::atomic::AtomicUsize,
    /// The job object (Windows): a number, because a handle cannot go between threads.
    #[cfg(windows)]
    job: std::sync::atomic::AtomicIsize,
}

/// The copies of the program that were started for the other screens. A copy that ends (a
/// screen that was unplugged, an error) is started again after a few seconds, and they are all
/// stopped when this is dropped; on Windows also when the program ends in any way (they share a
/// job object).
pub struct Others {
    shared: std::sync::Arc<Shared>,
}

impl Others {
    /// The screen numbers that were started.
    pub fn started(&self) -> Vec<usize> {
        self.shared.slots.lock().map(|s| s.iter().map(|x| x.n).collect()).unwrap_or_default()
    }

    /// How many times a copy that had ended was started again.
    pub fn restarts(&self) -> usize {
        self.shared.restarts.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl Drop for Others {
    fn drop(&mut self) {
        self.shared.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        // Windows: the copies watch this process and end by themselves, after their picture;
        // killing one could cut a picture in half and leave the screen waiting for the rest
        #[cfg(not(windows))]
        if let Ok(mut slots) = self.shared.slots.lock() {
            for s in slots.iter_mut() {
                if let Some(c) = s.child.as_mut() {
                    let _ = c.kill();
                }
            }
        }
        #[cfg(windows)]
        {
            let h = self.shared.job.swap(0, std::sync::atomic::Ordering::Relaxed);
            if h != 0 {
                unsafe {
                    let _ = windows::Win32::Foundation::CloseHandle(windows::Win32::Foundation::HANDLE(h as *mut std::ffi::c_void));
                }
            }
        }
    }
}

#[cfg(windows)]
#[allow(dead_code)]
fn make_job() -> Option<windows::Win32::Foundation::HANDLE> {
    use windows::Win32::System::JobObjects::*;
    unsafe {
        let job = CreateJobObjectW(None, None).ok()?;
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const std::ffi::c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if ok.is_err() {
            let _ = windows::Win32::Foundation::CloseHandle(job);
            return None;
        }
        Some(job)
    }
}

/// The log of a copy: `trofeo-screen2.log` next to its file.
fn log_path(file: &Path) -> PathBuf {
    file.with_extension("log")
}

/// Starts one copy for `file`; its output goes to the log (a new one at the first start, added
/// to afterwards).
fn spawn_one(shared: &Shared, file: &Path, append: bool) -> std::io::Result<std::process::Child> {
    use std::io::Write;
    let log = log_path(file);
    let opened = if append { std::fs::OpenOptions::new().create(true).append(true).open(&log) } else { std::fs::File::create(&log) };
    let mut cmd = std::process::Command::new(&shared.exe);
    cmd.arg("--config").arg(file).stdin(std::process::Stdio::null());
    match opened.and_then(|mut f| {
        if append {
            let _ = writeln!(f, "\n--- [{}] the copy ended; started again ---", stamp());
        }
        f.try_clone().map(|g| (f, g))
    }) {
        Ok((out, err)) => {
            cmd.stdout(out).stderr(err);
        }
        Err(_) => {
            cmd.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    // the copy ends by itself (finishing its picture) when this one ends
    cmd.env(crate::shutdown::PARENT_ENV, std::process::id().to_string());
    let child = cmd.spawn()?;
    #[cfg(windows)]
    {
        let job = shared.job.load(std::sync::atomic::Ordering::Relaxed);
        if job != 0 {
            use std::os::windows::io::AsRawHandle;
            unsafe {
                let _ = windows::Win32::System::JobObjects::AssignProcessToJobObject(
                    windows::Win32::Foundation::HANDLE(job as *mut std::ffi::c_void),
                    windows::Win32::Foundation::HANDLE(child.as_raw_handle()),
                );
            }
        }
    }
    Ok(child)
}

/// One look at the copies: those that ended are started again when their turn comes.
fn supervise(shared: &Shared, timing: &Timing) {
    let now = std::time::Instant::now();
    let Ok(mut slots) = shared.slots.lock() else { return };
    for s in slots.iter_mut() {
        if let Some(c) = s.child.as_mut() {
            match c.try_wait() {
                Ok(Some(status)) => {
                    let lived = now.duration_since(s.started);
                    s.quick_ends = if lived < timing.healthy_after { s.quick_ends + 1 } else { 0 };
                    let wait = (timing.restart_after * 2u32.saturating_pow(s.quick_ends.saturating_sub(1))).min(timing.max_wait);
                    s.next_start = now + wait;
                    s.child = None;
                    eprintln!("[{}] Screen {}: its copy ended ({status}) after {} s; starting it again in {} s", stamp(), s.n, lived.as_secs(), wait.as_secs());
                }
                Ok(None) => {}
                Err(_) => {}
            }
        }
        if s.child.is_none() && now >= s.next_start && !shared.stop.load(std::sync::atomic::Ordering::Relaxed) && !crate::shutdown::requested() {
            match spawn_one(shared, &s.file, true) {
                Ok(child) => {
                    shared.restarts.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    s.child = Some(child);
                    s.started = std::time::Instant::now();
                    println!("[{}] Screen {}: its copy is running again", stamp(), s.n);
                }
                Err(e) => {
                    s.next_start = now + timing.max_wait;
                    eprintln!("[{}] WARNING: could not start the copy for screen {} again: {e}", stamp(), s.n);
                }
            }
        }
    }
}

/// Starts a copy of `exe` for every other screen of the set whose first file is `base`
/// (`trofeo-screen2.conf`, ...), and keeps them going. Nothing happens when `base` is itself one
/// of the others, so a copy never starts more copies. What each copy prints goes to `<its file>.log`.
pub fn start_others(exe: &Path, base: &Path) -> Others {
    start_others_with(exe, base, Timing::default())
}

/// [`start_others`] with the times given (the tests use short ones).
pub fn start_others_with(exe: &Path, base: &Path, timing: Timing) -> Others {
    let shared = std::sync::Arc::new(Shared {
        exe: exe.to_path_buf(),
        slots: std::sync::Mutex::new(Vec::new()),
        stop: std::sync::atomic::AtomicBool::new(false),
        restarts: std::sync::atomic::AtomicUsize::new(0),
        #[cfg(windows)]
        job: std::sync::atomic::AtomicIsize::new(0),
    });
    let others = Others { shared: std::sync::Arc::clone(&shared) };
    if split(base).1 != 1 {
        return others;
    }
    let files: Vec<(usize, PathBuf)> = list(base).into_iter().filter(|(n, _)| *n > 1).collect();
    if files.is_empty() {
        return others;
    }
    // No job object that kills the copies with this one (Windows): a copy ended like that can be
    // cut in the middle of a picture. They watch this process and end by themselves.
    let now = std::time::Instant::now();
    for (n, file) in files {
        std::thread::sleep(timing.stagger);
        let child = match spawn_one(&shared, &file, false) {
            Ok(child) => {
                println!("Screen {n}: started a copy with {} (what it prints: {})", file.display(), log_path(&file).display());
                Some(child)
            }
            Err(e) => {
                eprintln!("WARNING: could not start the copy for screen {n} ({}): {e}", file.display());
                None
            }
        };
        if let Ok(mut slots) = shared.slots.lock() {
            slots.push(Slot { n, file, child, started: now, quick_ends: 0, next_start: now + timing.restart_after });
        }
    }
    let watch = std::sync::Arc::clone(&shared);
    crate::perflog::spawn("screens-watch", move || {
        while !watch.stop.load(std::sync::atomic::Ordering::Relaxed) {
            std::thread::sleep(timing.tick);
            if watch.stop.load(std::sync::atomic::Ordering::Relaxed) {
                break;
            }
            supervise(&watch, &timing);
        }
    });
    others
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_of_a_set_are_named_after_the_first() {
        let base = Path::new("C:/trofeo/trofeo.conf");
        assert_eq!(screen_path(base, 1), base);
        assert_eq!(screen_path(base, 2), Path::new("C:/trofeo/trofeo-screen2.conf"));
        // from any file of the set
        assert_eq!(screen_path(Path::new("C:/trofeo/trofeo-screen3.conf"), 2), Path::new("C:/trofeo/trofeo-screen2.conf"));
        assert_eq!(screen_path(Path::new("C:/trofeo/trofeo-screen3.conf"), 1), base);
        assert_eq!(screen_path(Path::new("my.conf"), 4), Path::new("my-screen4.conf"));
    }

    #[test]
    fn a_file_says_which_screen_of_the_set_it_is() {
        assert_eq!(split(Path::new("a/trofeo.conf")), (PathBuf::from("a/trofeo.conf"), 1));
        assert_eq!(split(Path::new("a/trofeo-screen2.conf")), (PathBuf::from("a/trofeo.conf"), 2));
        assert_eq!(split(Path::new("a/x-screen8.conf")), (PathBuf::from("a/x.conf"), 8));
        // not a screen number of the set: its own set
        assert_eq!(split(Path::new("a/trofeo-screen1.conf")).1, 1);
        assert_eq!(split(Path::new("a/trofeo-screen9.conf")).1, 1);
        assert_eq!(split(Path::new("a/trofeo-screenx.conf")).1, 1);
        assert_eq!(split(Path::new("a/-screen2.conf")).1, 1);
    }

    #[test]
    fn the_list_has_screen_one_and_the_files_that_exist() {
        let dir = std::env::temp_dir().join(format!("trofeo_screens_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let base = dir.join("trofeo.conf");
        assert_eq!(list(&base), vec![(1, base.clone())]);
        assert_eq!(next_free(&base), Some(2));
        std::fs::write(screen_path(&base, 2), "").unwrap();
        std::fs::write(screen_path(&base, 4), "").unwrap();
        let l = list(&screen_path(&base, 4));
        assert_eq!(l.iter().map(|(n, _)| *n).collect::<Vec<_>>(), vec![1, 2, 4]);
        assert_eq!(next_free(&base), Some(3));
        // a copy that is not the first one never starts others
        assert!(start_others(Path::new("does-not-exist"), &screen_path(&base, 2)).started().is_empty());
        // the first one starts a copy for each of the others, with their files, and logs them
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let exe = dir.join("fake_trofeo");
            std::fs::write(&exe, "#!/bin/sh\necho \"started with $1 $2\"\nsleep 2\n").unwrap();
            std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
            let others = start_others_with(&exe, &base, Timing { stagger: std::time::Duration::ZERO, ..Timing::default() });
            assert_eq!(others.started(), vec![2, 4]);
            std::thread::sleep(std::time::Duration::from_millis(400));
            let log = std::fs::read_to_string(screen_path(&base, 4).with_extension("log")).unwrap();
            assert!(log.contains("started with --config") && log.contains("trofeo-screen4.conf"), "{log}");
            drop(others); // they are stopped with it

            // a copy that ends is started again, by the time given, and its log keeps both runs
            let quick = dir.join("quick_trofeo");
            std::fs::write(&quick, "#!/bin/sh\necho ran\nexit 3\n").unwrap();
            std::fs::set_permissions(&quick, std::fs::Permissions::from_mode(0o755)).unwrap();
            let ms = std::time::Duration::from_millis;
            let others = start_others_with(&quick, &base, Timing { tick: ms(30), restart_after: ms(40), max_wait: ms(120), healthy_after: ms(10_000), stagger: ms(0) });
            std::thread::sleep(ms(1500));
            assert!(others.restarts() >= 3, "restarts: {}", others.restarts());
            drop(others);
            let log = std::fs::read_to_string(screen_path(&base, 2).with_extension("log")).unwrap();
            assert!(log.matches("ran").count() >= 3 && log.contains("started again"), "{log}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
