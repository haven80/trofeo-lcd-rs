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

/// The copies of the program that were started for the other screens. They are stopped when this
/// is dropped; on Windows also when the program ends in any way (they share a job object).
pub struct Others {
    children: Vec<(usize, std::process::Child)>,
    #[cfg(windows)]
    job: Option<windows::Win32::Foundation::HANDLE>,
}

impl Others {
    /// The screen numbers that were started.
    pub fn started(&self) -> Vec<usize> {
        self.children.iter().map(|(n, _)| *n).collect()
    }
}

impl Drop for Others {
    fn drop(&mut self) {
        for (_, c) in &mut self.children {
            let _ = c.kill();
        }
        #[cfg(windows)]
        if let Some(job) = self.job.take() {
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(job);
            }
        }
    }
}

#[cfg(windows)]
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

/// Starts a copy of `exe` for every other screen of the set whose first file is `base`
/// (`trofeo-screen2.conf`, ...). Nothing happens when `base` is itself one of the others, so a
/// copy never starts more copies. What each copy prints goes to `<its file>.log`.
pub fn start_others(exe: &Path, base: &Path) -> Others {
    #[allow(unused_mut)]
    let mut others = Others {
        children: Vec::new(),
        #[cfg(windows)]
        job: None,
    };
    if split(base).1 != 1 {
        return others;
    }
    let files: Vec<(usize, PathBuf)> = list(base).into_iter().filter(|(n, _)| *n > 1).collect();
    if files.is_empty() {
        return others;
    }
    #[cfg(windows)]
    {
        others.job = make_job();
    }
    for (n, file) in files {
        let log = file.with_extension("log");
        let mut cmd = std::process::Command::new(exe);
        cmd.arg("--config").arg(&file).stdin(std::process::Stdio::null());
        match std::fs::File::create(&log).and_then(|f| f.try_clone().map(|g| (f, g))) {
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
        match cmd.spawn() {
            Ok(child) => {
                #[cfg(windows)]
                if let Some(job) = others.job {
                    use std::os::windows::io::AsRawHandle;
                    unsafe {
                        let _ = windows::Win32::System::JobObjects::AssignProcessToJobObject(job, windows::Win32::Foundation::HANDLE(child.as_raw_handle()));
                    }
                }
                println!("Screen {n}: started a copy with {} (what it prints: {})", file.display(), log.display());
                others.children.push((n, child));
            }
            Err(e) => eprintln!("WARNING: could not start the copy for screen {n} ({}): {e}", file.display()),
        }
    }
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
            let others = start_others(&exe, &base);
            assert_eq!(others.started(), vec![2, 4]);
            std::thread::sleep(std::time::Duration::from_millis(400));
            let log = std::fs::read_to_string(screen_path(&base, 4).with_extension("log")).unwrap();
            assert!(log.contains("started with --config") && log.contains("trofeo-screen4.conf"), "{log}");
            drop(others); // they are stopped with it
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
