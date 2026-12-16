//! What the app asks of its own windows that GPUI does not do.
//!
//! The overlay covers the whole screen, lets every click through to what is under it and stays out of
//! pictures of the screen, so a model never sees it. The panel is hidden and shown again by the shortcut, and while a goal is
//! worked on it comes in front without taking the keyboard, which must stay where the goal is typing.
//!
//! Each of these is one or two calls into the system, and each is a request: a window that could not
//! do one still works, so nothing here fails. On macOS they are only made from the main thread, where
//! AppKit allows them; from any other thread they do nothing.

use raw_window_handle::HasWindowHandle;

/// Clicks, and the pointer, go through the window to whatever is under it.
pub fn pass_clicks_through(window: &impl HasWindowHandle) {
    system::pass_clicks_through(window);
}

/// Pictures and recordings of the screen are taken as if the window were not there.
pub fn keep_out_of_pictures(window: &impl HasWindowHandle) {
    system::keep_out_of_pictures(window);
}

/// The window stays above every other, also when another program is in front.
pub fn keep_above(window: &impl HasWindowHandle) {
    system::keep_above(window);
}

/// The window has no frame and covers the whole of its screen, the menu bar and the Dock too: the
/// system keeps a window with a title below the menu bar otherwise.
pub fn cover_screen(window: &impl HasWindowHandle) {
    system::cover_screen(window);
}

/// Hides the window. It keeps its place, and comes back there.
pub fn hide(window: &impl HasWindowHandle) {
    system::hide(window);
}

/// Brings the window to the front with the keyboard, from hidden or minimized too.
pub fn show(window: &impl HasWindowHandle) {
    system::show(window);
}

/// Brings the window in front of every other without taking the keyboard.
pub fn raise(window: &impl HasWindowHandle) {
    system::raise(window);
}

/// Whether the window can be seen: neither hidden nor minimized.
pub fn is_shown(window: &impl HasWindowHandle) -> bool {
    system::is_shown(window)
}

/// The window's button in the Dock or on the taskbar asks for attention, until the window is used.
pub fn call_attention(window: &impl HasWindowHandle) {
    system::call_attention(window);
}

#[cfg(target_os = "macos")]
mod system {
    use std::ptr;

    use objc2::encode::{Encode, Encoding};
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    /// `NSWindowSharingNone`.
    const SHARING_NONE: usize = 0;
    /// `NSPopUpMenuWindowLevel`: above every window of every program, as menus are.
    const POP_UP_LEVEL: isize = 101;
    /// `NSCriticalRequest`: the Dock icon bounces until the app is used.
    const CRITICAL_REQUEST: isize = 0;
    /// `NSWindowStyleMaskNonactivatingPanel`, and no other: no title, no frame, and pressing it never
    /// makes the app active.
    const NON_ACTIVATING_PANEL: usize = 1 << 7;

    /// `NSRect`, as AppKit lays it out.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    }

    const POINT: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
    const SIZE: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);

    // SAFETY: `Rect` is `#[repr(C)]`, and its fields are those of `CGRect`: a `CGPoint` and a `CGSize`,
    // each two doubles, in that order.
    unsafe impl Encode for Rect {
        const ENCODING: Encoding = Encoding::Struct("CGRect", &[POINT, SIZE]);
    }

    fn is_main_thread() -> bool {
        // SAFETY: `+[NSThread isMainThread]` takes nothing and may be asked from any thread.
        unsafe { msg_send![class!(NSThread), isMainThread] }
    }

    /// Runs `work` with the `NSWindow` of `window`, on the main thread only.
    fn with_window<T>(window: &impl HasWindowHandle, work: impl FnOnce(&AnyObject) -> T) -> Option<T> {
        let handle = window.window_handle().ok()?;
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
            return None;
        };
        if !is_main_thread() {
            return None;
        }
        // SAFETY: the handle is borrowed from a live window for the length of this call, so its view
        // is a live `NSView`, and this is the main thread, where AppKit may be called.
        let ns_window: *mut AnyObject = unsafe { msg_send![handle.ns_view.cast::<AnyObject>().as_ref(), window] };
        // SAFETY: a view's window is null or a live `NSWindow`, owned by AppKit for as long as the view
        // is in it, which is longer than this call.
        let ns_window = unsafe { ns_window.as_ref() }?;
        Some(work(ns_window))
    }

    fn app() -> Option<&'static AnyObject> {
        // SAFETY: `+[NSApplication sharedApplication]` is asked on the main thread, where every caller
        // is, and returns the one application object, which lives as long as the process.
        let app: *mut AnyObject = unsafe { msg_send![class!(NSApplication), sharedApplication] };
        // SAFETY: as above, it is null or the application object.
        unsafe { app.as_ref() }
    }

    pub fn pass_clicks_through(window: &impl HasWindowHandle) {
        with_window(window, |window| {
            // SAFETY: `setIgnoresMouseEvents:` takes a BOOL, on a live window, on the main thread.
            let () = unsafe { msg_send![window, setIgnoresMouseEvents: true] };
        });
    }

    pub fn keep_out_of_pictures(window: &impl HasWindowHandle) {
        with_window(window, |window| {
            // SAFETY: `setSharingType:` takes an `NSWindowSharingType`, which is an NSUInteger.
            let () = unsafe { msg_send![window, setSharingType: SHARING_NONE] };
        });
    }

    pub fn keep_above(window: &impl HasWindowHandle) {
        with_window(window, |window| {
            // SAFETY: `setLevel:` takes an `NSWindowLevel`, which is an NSInteger.
            let () = unsafe { msg_send![window, setLevel: POP_UP_LEVEL] };
        });
    }

    pub fn cover_screen(window: &impl HasWindowHandle) {
        with_window(window, |window| {
            // SAFETY: `screen` takes nothing and returns the window's screen, owned by AppKit, or null
            // when the window is on none.
            let screen: *mut AnyObject = unsafe { msg_send![window, screen] };
            // SAFETY: null or a live `NSScreen`, as above.
            let Some(screen) = (unsafe { screen.as_ref() }) else { return };
            // SAFETY: `frame` takes nothing and returns an `NSRect`, which `Rect` is laid out as.
            let frame: Rect = unsafe { msg_send![screen, frame] };
            // SAFETY: `setStyleMask:` takes an NSUInteger mask; with no title the frame is not kept
            // below the menu bar. `setFrame:display:` takes an `NSRect` and a BOOL.
            unsafe {
                let () = msg_send![window, setStyleMask: NON_ACTIVATING_PANEL];
                let () = msg_send![window, setFrame: frame, display: true];
            }
        });
    }

    pub fn hide(window: &impl HasWindowHandle) {
        with_window(window, |window| {
            // SAFETY: `orderOut:` takes a sender, which may be nil.
            let () = unsafe { msg_send![window, orderOut: ptr::null::<AnyObject>()] };
        });
    }

    pub fn show(window: &impl HasWindowHandle) {
        with_window(window, |window| {
            if let Some(app) = app() {
                // SAFETY: `activateIgnoringOtherApps:` takes a BOOL, on the application object.
                let () = unsafe { msg_send![app, activateIgnoringOtherApps: true] };
            }
            // SAFETY: both take a sender, which may be nil, on a live window, on the main thread.
            unsafe {
                let () = msg_send![window, deminiaturize: ptr::null::<AnyObject>()];
                let () = msg_send![window, makeKeyAndOrderFront: ptr::null::<AnyObject>()];
            }
        });
    }

    pub fn raise(window: &impl HasWindowHandle) {
        // SAFETY: both take nothing but a nil sender, on a live window, on the main thread. Neither
        // makes the window key, so the keyboard stays where it was.
        with_window(window, |window| unsafe {
            let () = msg_send![window, deminiaturize: ptr::null::<AnyObject>()];
            let () = msg_send![window, orderFrontRegardless];
        });
    }

    pub fn is_shown(window: &impl HasWindowHandle) -> bool {
        // SAFETY: both take nothing and return a BOOL.
        with_window(window, |window| unsafe {
            let visible: bool = msg_send![window, isVisible];
            let minimized: bool = msg_send![window, isMiniaturized];
            visible && !minimized
        })
        .unwrap_or(false)
    }

    pub fn call_attention(window: &impl HasWindowHandle) {
        with_window(window, |_| {
            if let Some(app) = app() {
                // SAFETY: `requestUserAttention:` takes an `NSRequestUserAttentionType`, an NSUInteger
                // sized integer, and returns the request's number, which is not needed.
                let _: isize = unsafe { msg_send![app, requestUserAttention: CRITICAL_REQUEST] };
            }
        });
    }
}

#[cfg(windows)]
mod system {
    use std::ffi::c_void;
    use std::mem;

    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FLASHW_ALL, FLASHW_TIMERNOFG, FLASHWINFO, FlashWindowEx, GWL_EXSTYLE, GetWindowLongPtrW, HWND_NOTOPMOST, HWND_TOPMOST, IsIconic,
        IsWindowVisible, LWA_ALPHA, SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SetForegroundWindow, SetLayeredWindowAttributes, SetWindowDisplayAffinity, SetWindowLongPtrW, SetWindowPos, ShowWindow,
        WDA_EXCLUDEFROMCAPTURE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
    };

    /// Runs `work` with the `HWND` of `window`.
    fn with_window<T>(window: &impl HasWindowHandle, work: impl FnOnce(HWND) -> T) -> Option<T> {
        let handle = window.window_handle().ok()?;
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return None;
        };
        Some(work(handle.hwnd.get() as *mut c_void))
    }

    pub fn pass_clicks_through(window: &impl HasWindowHandle) {
        with_window(window, |hwnd| {
            // Layered and transparent: clicks fall through. Also never activated by a click, and left
            // off the taskbar and Alt+Tab.
            let added = (WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) as isize;
            // SAFETY: `hwnd` names a live window, borrowed for this call; the style is read and written
            // whole, and a layered window is drawn at full opacity so its own transparency is kept.
            unsafe {
                let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | added);
                SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
            }
        });
    }

    pub fn keep_out_of_pictures(window: &impl HasWindowHandle) {
        // SAFETY: `hwnd` names a live top-level window of this process, borrowed for this call.
        with_window(window, |hwnd| unsafe { SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) });
    }

    pub fn keep_above(window: &impl HasWindowHandle) {
        // SAFETY: `hwnd` names a live window; the flags leave its place, size and activation alone.
        with_window(window, |hwnd| unsafe {
            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)
        });
    }

    /// A window on Windows is not kept off the taskbar, so the size it was made with is the screen.
    pub fn cover_screen(_window: &impl HasWindowHandle) {}

    pub fn hide(window: &impl HasWindowHandle) {
        // SAFETY: `hwnd` names a live window, borrowed for this call.
        with_window(window, |hwnd| unsafe { ShowWindow(hwnd, SW_HIDE) });
    }

    pub fn show(window: &impl HasWindowHandle) {
        // SAFETY: `hwnd` names a live window, borrowed for this call.
        with_window(window, |hwnd| unsafe {
            ShowWindow(hwnd, if IsIconic(hwnd) != 0 { SW_RESTORE } else { SW_SHOW });
            SetForegroundWindow(hwnd);
        });
    }

    pub fn raise(window: &impl HasWindowHandle) {
        // SAFETY: `hwnd` names a live window. Above every window for a moment is in front of them all
        // afterwards, and nothing here activates it.
        with_window(window, |hwnd| unsafe {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags);
            SetWindowPos(hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, flags);
        });
    }

    pub fn is_shown(window: &impl HasWindowHandle) -> bool {
        // SAFETY: `hwnd` names a live window, borrowed for this call.
        with_window(window, |hwnd| unsafe { IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 }).unwrap_or(false)
    }

    pub fn call_attention(window: &impl HasWindowHandle) {
        with_window(window, |hwnd| {
            let flash = FLASHWINFO {
                cbSize: mem::size_of::<FLASHWINFO>() as u32,
                hwnd,
                dwFlags: FLASHW_ALL | FLASHW_TIMERNOFG,
                uCount: 0,
                dwTimeout: 0,
            };
            // SAFETY: `flash` is a whole `FLASHWINFO` that lives through the call.
            unsafe { FlashWindowEx(&flash) };
        });
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod system {
    use raw_window_handle::HasWindowHandle;

    pub fn pass_clicks_through(_window: &impl HasWindowHandle) {}
    pub fn keep_out_of_pictures(_window: &impl HasWindowHandle) {}
    pub fn keep_above(_window: &impl HasWindowHandle) {}
    pub fn cover_screen(_window: &impl HasWindowHandle) {}
    pub fn hide(_window: &impl HasWindowHandle) {}
    pub fn show(_window: &impl HasWindowHandle) {}
    pub fn raise(_window: &impl HasWindowHandle) {}
    pub fn is_shown(_window: &impl HasWindowHandle) -> bool {
        true
    }
    pub fn call_attention(_window: &impl HasWindowHandle) {}
}
