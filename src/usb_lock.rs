//! A lock that the copies of the program (one for each screen) share, so that only one of them
//! talks to the USB at a time: opening a screen, the handshake and every picture go through it.
//! On Windows it is a named mutex; elsewhere it does nothing. It never blocks for long (a copy
//! that cannot get it in a few seconds goes on) and a copy that cannot open the mutex at all
//! (another privilege level) works as before.

use std::time::Duration;

/// Held while one copy writes to the USB; let go when dropped.
pub struct UsbGuard {
    #[cfg(windows)]
    held: Option<isize>,
}

/// Waits (at most `max`) for the other copies to finish what they are sending.
pub fn lock(max: Duration) -> UsbGuard {
    #[cfg(windows)]
    {
        use std::sync::OnceLock;
        use windows::core::w;
        use windows::Win32::Foundation::{HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0};
        use windows::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
        static MUTEX: OnceLock<isize> = OnceLock::new();
        let h = *MUTEX.get_or_init(|| unsafe { CreateMutexW(None, false, w!("Local\\trofeo_lcd_usb")).map(|h| h.0 as isize).unwrap_or(0) });
        if h == 0 {
            return UsbGuard { held: None };
        }
        let r = unsafe { WaitForSingleObject(HANDLE(h as *mut core::ffi::c_void), max.as_millis().min(u32::MAX as u128) as u32) };
        UsbGuard { held: if r == WAIT_OBJECT_0 || r == WAIT_ABANDONED { Some(h) } else { None } }
    }
    #[cfg(not(windows))]
    {
        let _ = max;
        UsbGuard {}
    }
}

impl Drop for UsbGuard {
    fn drop(&mut self) {
        #[cfg(windows)]
        if let Some(h) = self.held.take() {
            unsafe {
                let _ = windows::Win32::System::Threading::ReleaseMutex(windows::Win32::Foundation::HANDLE(h as *mut core::ffi::c_void));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lock_can_be_taken_and_let_go_again() {
        let a = lock(Duration::from_millis(200));
        drop(a);
        let _b = lock(Duration::from_millis(200));
    }
}
