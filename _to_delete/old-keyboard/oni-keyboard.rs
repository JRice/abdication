//! Keyboard focus for typing into the panel.
//!
//! On Windows the window vizia draws in (through baseview) never asks for keyboard focus, so
//! key presses keep going to the host and typed text never arrives. Clicking a text box
//! therefore takes the focus by hand, and finishing the edit hands it back to the host's
//! window. Other platforms deliver keys without this.

#[cfg(windows)]
mod platform {
    use std::ptr::null_mut;

    use winapi::shared::windef::POINT;
    use winapi::um::processthreadsapi::GetCurrentThreadId;
    use winapi::um::winuser::{GetCursorPos, GetFocus, GetParent, GetWindowThreadProcessId, SetFocus, WindowFromPoint};

    /// Gives keyboard focus to the window under the pointer, if it is one of this thread's
    /// (the panel's own window, since this runs as it handles a click).
    pub fn take() {
        unsafe {
            let mut at = POINT { x: 0, y: 0 };
            if GetCursorPos(&mut at) == 0 {
                return;
            }
            let window = WindowFromPoint(at);
            if !window.is_null() && GetWindowThreadProcessId(window, null_mut()) == GetCurrentThreadId() {
                SetFocus(window);
            }
        }
    }

    /// Passes focus from the panel's window to its parent, so the host's shortcuts work again.
    pub fn give_back() {
        unsafe {
            let focused = GetFocus();
            if !focused.is_null() {
                SetFocus(GetParent(focused));
            }
        }
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn take() {}
    pub fn give_back() {}
}

pub use platform::{give_back, take};
