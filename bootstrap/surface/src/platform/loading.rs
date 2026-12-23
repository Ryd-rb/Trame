//! Win32 launch feedback is separate from application input and rendering.
//! No window or user input is exposed by a hidden device probe.
use super::*;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use winapi::{
    shared::winerror::ERROR_ALREADY_EXISTS,
    um::{synchapi::CreateMutexW, wingdi::*},
};

struct Progress {
    hwnd: HWND,
    began: Instant,
    completed: usize,
    total: usize,
    seconds: u64,
    closing: bool,
}
thread_local! {
    static PROGRESS: RefCell<Option<Progress>> = const { RefCell::new(None) };
}

// Protect only the launch interval. A handle holds the named object alive
// even when no thread owns the mutex. Exiting releases it automatically.
fn reserve(title: &str) -> Result<OwnedHandle, String> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    title.hash(&mut hash);
    let name = wide(&format!("Local\\TramePreparing-{:016x}", hash.finish()));
    // SAFETY: the name is NUL terminated. This call creates a new handle
    // on either kind of success. Take ownership before testing for a prior launch.
    unsafe {
        let handle = CreateMutexW(null_mut(), 0, name.as_ptr());
        let error = std::io::Error::last_os_error();
        if handle.is_null() {
            return Err(error.to_string());
        }
        let guard = OwnedHandle::from_raw_handle(handle.cast());
        if error.raw_os_error() == Some(ERROR_ALREADY_EXISTS as i32) {
            return Err(
                "Already preparing the GPU. Please wait for the first window to finish loading."
                    .into(),
            );
        }
        Ok(guard)
    }
}

pub(super) struct Launch {
    _guard: OwnedHandle,
}
impl Launch {
    pub(super) fn show(window: &Window) -> Result<Self, String> {
        let launch = Self {
            _guard: reserve(TITLE)?,
        };
        PROGRESS.with_borrow_mut(|p| {
            *p = Some(Progress {
                hwnd: window.0,
                began: Instant::now(),
                completed: 0,
                total: COMPUTE.map_or(0, |plan| plan.kernels.len()),
                seconds: 0,
                closing: false,
            });
        });
        // SAFETY: this is the current thread's newly created, live HWND.
        unsafe {
            ShowWindow(window.0, SW_SHOW);
            UpdateWindow(window.0);
        }
        Ok(launch)
    }
    pub(super) fn cancelled(&self) -> bool {
        PROGRESS.with_borrow(|p| p.as_ref().is_some_and(|p| p.closing))
    }
}
impl Drop for Launch {
    fn drop(&mut self) {
        PROGRESS.with_borrow_mut(|p| *p = None);
    }
}

/// Called by the window thread while workers build independent pipelines.
pub(crate) fn update(completed: usize) -> bool {
    if !PROGRESS.with_borrow(|p| p.is_some()) {
        return true;
    }
    let live = Window::dispatch_pending();
    let (hwnd, changed, keep) = PROGRESS.with_borrow_mut(|slot| {
        let p = slot.as_mut().unwrap();
        let seconds = p.began.elapsed().as_secs();
        let changed = completed != p.completed || p.seconds != seconds || !live;
        p.closing |= !live;
        p.completed = completed;
        p.seconds = seconds;
        (p.hwnd, changed, !p.closing)
    });
    if changed {
        // SAFETY: no progress borrow crosses reentrant message processing.
        unsafe {
            InvalidateRect(hwnd, null(), 0);
            UpdateWindow(hwnd);
        }
    }
    keep
}

pub(super) fn message(h: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    if !PROGRESS.with_borrow(|p| p.as_ref().is_some_and(|p| p.hwnd == h)) {
        return None;
    }
    // SAFETY: loading is scoped to the current thread's window. Let Windows
    // manage sizing, activation and the system menu. Do not accumulate gestures.
    unsafe {
        if msg == WM_CLOSE || (msg == WM_KEYDOWN && wp == VK_ESCAPE as usize) {
            PROGRESS.with_borrow_mut(|p| p.as_mut().unwrap().closing = true);
            InvalidateRect(h, null(), 0);
        } else if msg == WM_PAINT {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(h, &mut ps);
            if !dc.is_null() {
                let mut area: RECT = zeroed();
                GetClientRect(h, &mut area);
                PROGRESS.with_borrow(|p| draw(dc, area, p.as_ref().unwrap()));
            }
            EndPaint(h, &ps);
        } else if msg != WM_ERASEBKGND {
            return Some(DefWindowProcW(h, msg, wp, lp));
        }
    }
    Some(0)
}

fn draw(dc: HDC, area: RECT, p: &Progress) {
    // SAFETY: between BeginPaint and EndPaint on the owning thread. Each
    // select restores its predecessor. Application shaders never use this DC.
    unsafe {
        let w = area.right;
        let y = area.bottom / 2;
        let s = (w.min(area.bottom * 2) / 48).clamp(12, 36);
        let x = w / 2 - 9 * s;
        let fill = |r: RECT, color| {
            let brush = CreateSolidBrush(color);
            if !brush.is_null() {
                FillRect(dc, &r, brush);
                DeleteObject(brush.cast());
            }
        };
        fill(area, 0x001d1512);
        SetBkMode(dc, TRANSPARENT as i32);
        let text = |label: &str, top, size: i32, weight, color| {
            let font = CreateFontW(
                -size,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                0,
                0,
                CLEARTYPE_QUALITY,
                0,
                wide("Segoe UI").as_ptr(),
            );
            if !font.is_null() {
                let old = SelectObject(dc, font.cast());
                SetTextColor(dc, color);
                let mut r = RECT {
                    left: 0,
                    top,
                    right: w,
                    bottom: top + size * 2,
                };
                let mut data = wide(label);
                DrawTextW(
                    dc,
                    data.as_mut_ptr(),
                    -1,
                    &mut r,
                    DT_CENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
                );
                SelectObject(dc, old);
                DeleteObject(font.cast());
            }
        };
        text(TITLE, y - 4 * s, s * 3 / 2, FW_SEMIBOLD, 0x00e7eff8);
        let caption = if p.closing {
            "Closing when the driver finishes its current work".to_string()
        } else if p.completed == p.total {
            "Preparing the first frame".to_string()
        } else {
            format!(
                "Preparing GPU programs    {} / {}     ·     {} s",
                p.completed, p.total, p.seconds
            )
        };
        text(&caption, y - s, 3 * s / 4, FW_MEDIUM, 0x007ebcff);
        let mut bar = RECT {
            left: x,
            right: w - x,
            top: y + s / 2,
            bottom: y + s / 2 + (s / 7).max(2),
        };
        fill(bar, 0x003e3331);
        bar.right = x + ((w - 2 * x) as usize * p.completed / p.total.max(1)) as i32;
        fill(bar, 0x00518ffa);
        if !p.closing {
            text(
                "The first launch can take several minutes.",
                y + 3 * s / 2,
                3 * s / 5,
                FW_NORMAL,
                0x00c5bdb7,
            );
            text(
                "Esc to cancel",
                y + 5 * s / 2,
                3 * s / 5,
                FW_NORMAL,
                0x00c5bdb7,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reservation_is_local_to_a_launch_and_title() {
        let title = format!("test-{}", std::process::id());
        let guard = reserve(&title).unwrap();
        assert!(reserve(&title).is_err());
        assert!(reserve(&(title.clone() + "-other")).is_ok());
        drop(guard);
        assert!(reserve(&title).is_ok());
        assert!(update(3));
    }
}
