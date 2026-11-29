//! Keyboard focus for typing into a plugin panel (Oni, Akmē, Abdication).
//!
//! On Windows the window vizia draws in (through baseview) never asks for the keyboard, so
//! key presses stay with the host and typed text never arrives. A text box therefore calls
//! `take` when it is clicked and `give_back` when typing ends.
//!
//! Windows only delivers keys to a window inside the active top-level window, and Bitwig's
//! plugin window isn't always the active one (typing worked in Oni one morning and not that
//! afternoon with the same code), so `take` also activates the window's top-level first.
//!
//! Each attempt is logged to `abdicant-keyfocus.log` in the temp folder (%TEMP%), so a
//! failure can be diagnosed from what Windows actually did.

#[cfg(windows)]
mod platform {
    use std::fmt::Write as _;
    use std::io::Write as _;
    use std::ptr::null_mut;
    use std::sync::Mutex;

    use winapi::shared::windef::{HWND, POINT};
    use winapi::um::errhandlingapi::GetLastError;
    use winapi::um::processthreadsapi::GetCurrentThreadId;
    use winapi::um::winuser::{
        GetActiveWindow, GetAncestor, GetCursorPos, GetFocus, GetForegroundWindow, GetParent, GetWindowThreadProcessId, IsWindow,
        SetActiveWindow, SetFocus, SetForegroundWindow, WindowFromPoint, GA_ROOT,
    };

    const LOG_NAME: &str = "abdicant-keyfocus.log";
    const LOG_LIMIT: u64 = 256 * 1024;

    /// Where focus was before `take`, to hand it back to (as a number: HWNDs aren't Send).
    static BEFORE: Mutex<Option<usize>> = Mutex::new(None);

    fn log(text: &str) {
        let path = std::env::temp_dir().join(LOG_NAME);
        let too_big = std::fs::metadata(&path).map(|m| m.len() > LOG_LIMIT).unwrap_or(false);
        let file = std::fs::OpenOptions::new().create(true).append(!too_big).write(true).truncate(too_big).open(&path);
        if let Ok(mut file) = file {
            let _ = writeln!(file, "{text}");
        }
    }

    fn thread_of(window: HWND) -> u32 {
        unsafe { GetWindowThreadProcessId(window, null_mut()) }
    }

    /// Gives the keyboard to the panel window under the pointer (this runs as it handles a
    /// click, so that is the panel that was clicked). `owner` names the plugin in the log.
    pub fn take(owner: &str) {
        let mut log_line = format!("[{owner}] take:");
        unsafe {
            let mut at = POINT { x: 0, y: 0 };
            if GetCursorPos(&mut at) == 0 {
                return log(&format!("{log_line} no cursor position"));
            }
            let window = WindowFromPoint(at);
            let me = GetCurrentThreadId();
            let _ = write!(log_line, " window {window:?} (thread {} vs ours {me})", thread_of(window));
            if window.is_null() || thread_of(window) != me {
                return log(&format!("{log_line}: not ours, left alone"));
            }
            let root = GetAncestor(window, GA_ROOT);
            let _ = write!(log_line, ", top-level {root:?} (thread {}), foreground {:?}, active {:?}, focus {:?}",
                thread_of(root), GetForegroundWindow(), GetActiveWindow(), GetFocus());
            *BEFORE.lock().unwrap() = Some(GetFocus() as usize);
            if GetForegroundWindow() != root {
                let ok = SetForegroundWindow(root);
                let _ = write!(log_line, "; SetForegroundWindow {ok}");
            }
            if thread_of(root) == me && GetActiveWindow() != root {
                let previous = SetActiveWindow(root);
                let _ = write!(log_line, "; SetActiveWindow was {previous:?}");
            }
            let previous = SetFocus(window);
            let error = if previous.is_null() { GetLastError() } else { 0 };
            let _ = write!(log_line, "; SetFocus was {previous:?} (error {error}), focus now {:?}", GetFocus());
        }
        log(&log_line);
    }

    /// Hands the keyboard back to where it was before `take` (or to the panel's parent), so
    /// the host's shortcuts work again.
    pub fn give_back() {
        unsafe {
            let focused = GetFocus();
            if focused.is_null() {
                return;
            }
            let before = BEFORE.lock().unwrap().take().map(|w| w as HWND).filter(|&w| !w.is_null() && IsWindow(w) != 0 && w != focused);
            let target = before.unwrap_or_else(|| GetParent(focused));
            SetFocus(target);
            log(&format!("give back: focus {focused:?} -> {target:?}, now {:?}", GetFocus()));
        }
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn take(_owner: &str) {}
    pub fn give_back() {}
}

pub use platform::{give_back, take};
