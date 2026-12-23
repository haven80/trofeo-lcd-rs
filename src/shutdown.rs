//! Closing the program without cutting a picture in half.
//!
//! The screen gets its pictures in pieces; a program that is ended in the middle of one (Windows
//! shutting down, the tray's Exit, the first copy of a set of screens ending) can leave the screen
//! waiting for the rest, and some screens then stop answering altogether until they are unplugged.
//! So: the end is asked for here (`request`), the main loop looks at `requested()` before each
//! picture, finishes the one it is sending, lets go of the screen and only then ends the program.
//!
//! What asks for it: Ctrl+C, closing the window, logging off or shutting Windows down (the
//! console events, which wait for the loop to finish, at most a few seconds), the tray's Exit,
//! and, for the other copies of a set of screens, the end of the first copy (`TROFEO_PARENT_PID`).

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

static STOP: AtomicBool = AtomicBool::new(false);
static DONE: AtomicBool = AtomicBool::new(false);

/// The name of the environment variable with the process number of the first copy, given to the
/// others so that they end when it ends.
pub const PARENT_ENV: &str = "TROFEO_PARENT_PID";

/// Has the end been asked for?
pub fn requested() -> bool {
    STOP.load(Relaxed)
}

/// Asks for the end of the program.
pub fn request() {
    STOP.store(true, Relaxed);
}

/// Said by the main loop when it has let go of the screen: the waiting events may go on.
pub fn finished() {
    DONE.store(true, Relaxed);
}

/// Asks for the end and waits (at most `max`) for the main loop to say that it is done.
pub fn request_and_wait(max: Duration) {
    request();
    wait_done(max);
}

fn wait_done(max: Duration) {
    let t = Instant::now();
    while !DONE.load(Relaxed) && t.elapsed() < max {
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Listens to the console events and, for a copy started by another one, to the end of that one.
pub fn install() {
    #[cfg(windows)]
    windows_impl::install();
}

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use windows::Win32::Foundation::{BOOL, CloseHandle, WAIT_TIMEOUT};
    use windows::Win32::System::Console::SetConsoleCtrlHandler;
    use windows::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};

    unsafe extern "system" fn handler(event: u32) -> BOOL {
        match event {
            // Ctrl+C, Ctrl+Break
            0 | 1 => {
                request();
                BOOL(1)
            }
            // closing the window, logging off, shutting down: Windows ends the program as soon as
            // this returns, so it waits for the picture in flight and for the screen to be let go
            2 | 5 | 6 => {
                request_and_wait(Duration::from_secs(4));
                BOOL(1)
            }
            _ => BOOL(0),
        }
    }

    pub fn install() {
        unsafe {
            let _ = SetConsoleCtrlHandler(Some(handler), true);
        }
        let parent: Option<u32> = std::env::var(PARENT_ENV).ok().and_then(|v| v.trim().parse().ok());
        if let Some(pid) = parent {
            crate::perflog::spawn("watch-first-copy", move || unsafe {
                let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else {
                    // the first copy is already gone
                    request();
                    return;
                };
                loop {
                    if WaitForSingleObject(h, 500) != WAIT_TIMEOUT {
                        break;
                    }
                }
                let _ = CloseHandle(h);
                request();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asking_for_the_end_is_seen_and_the_wait_ends_when_it_is_done() {
        // one test only: the flags are global
        assert!(!requested());
        request();
        assert!(requested());
        let t = Instant::now();
        crate::perflog::spawn("test-finish", || {
            std::thread::sleep(Duration::from_millis(100));
            finished();
        });
        request_and_wait(Duration::from_secs(5));
        assert!(t.elapsed() < Duration::from_secs(2));
    }
}
