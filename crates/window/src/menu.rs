//! The system's own pop-up menu, for choosing one of a few things: on macOS the menu of a pop-up
//! button, opened over it with the chosen item where the button is; on Windows a menu under it.
//!
//! The menu runs its own loop until it is closed, which GPUI must not be inside of, as the window it
//! draws keeps drawing meanwhile. So it opens a moment later, from the system's own loop, and the
//! answer is given to `chosen` then.

use raw_window_handle::HasWindowHandle;

/// Where the menu opens: the control it belongs to, in the window's points from its top left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Opens a menu of `items` at `place`, with `selected` marked, and gives `chosen` the one picked, or
/// nothing when it was closed without a pick or the marked one was picked again. Where the system
/// has no such menu, or cannot open one, `chosen` is given nothing at once. Menus asked for before
/// the loop comes round open in the order they were asked for.
pub fn pop_up(
    window: &impl HasWindowHandle,
    items: Vec<String>,
    selected: Option<usize>,
    place: Place,
    chosen: impl FnOnce(Option<usize>) + 'static,
) {
    system::pop_up(window, items, selected, place, Box::new(chosen));
}

type Chosen = Box<dyn FnOnce(Option<usize>)>;

#[cfg(target_os = "macos")]
mod system {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::ffi::c_void;
    use std::ptr::{self, NonNull};

    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use raw_window_handle::HasWindowHandle;

    use super::{Chosen, Place};
    use crate::mac::{Rect, ns_string, view_of};

    /// A menu waiting for the main loop to come round.
    struct Waiting {
        view: NonNull<AnyObject>,
        items: Vec<String>,
        selected: Option<usize>,
        place: Place,
        chosen: Chosen,
    }

    thread_local! {
        static WAITING: RefCell<VecDeque<Waiting>> = const { RefCell::new(VecDeque::new()) };
    }

    #[repr(C)]
    struct DispatchQueue {
        _private: [u8; 0],
    }

    unsafe extern "C" {
        /// The main queue, which runs on the main thread from its loop.
        static _dispatch_main_q: DispatchQueue;
        fn dispatch_async_f(queue: *const DispatchQueue, context: *mut c_void, work: extern "C" fn(*mut c_void));
    }

    pub fn pop_up(window: &impl HasWindowHandle, items: Vec<String>, selected: Option<usize>, place: Place, chosen: Chosen) {
        let Some(view) = view_of(window) else {
            return chosen(None);
        };
        // SAFETY: the view is live while `window` is borrowed; retaining it keeps it so until the menu
        // has been shown, when it is released.
        let _: *mut AnyObject = unsafe { msg_send![view.as_ref(), retain] };
        WAITING.with(|waiting| {
            waiting.borrow_mut().push_back(Waiting {
                view,
                items,
                selected,
                place,
                chosen,
            });
        });
        // SAFETY: the main queue is a static of libdispatch; `open` takes no context and runs later
        // on the main thread, which this is.
        unsafe { dispatch_async_f(&raw const _dispatch_main_q, ptr::null_mut(), open) };
    }

    extern "C" fn open(_context: *mut c_void) {
        let Some(waiting) = WAITING.with(|waiting| waiting.borrow_mut().pop_front()) else {
            return;
        };
        let picked = show(&waiting);
        // SAFETY: the view was retained when the menu was asked for, and is released once.
        let () = unsafe { msg_send![waiting.view.as_ref(), release] };
        (waiting.chosen)(picked);
    }

    fn show(waiting: &Waiting) -> Option<usize> {
        let empty = ns_string("")?;
        // SAFETY: on the main thread, from its loop. The cell is made here with `alloc`/`init` and
        // released here. Items are added to its menu by title, with no action and no key; the menu
        // copies each title. `performClickWithFrame:inView:` opens the menu over that frame of the
        // view, which was retained, and returns when it is closed.
        unsafe {
            let cell: *mut AnyObject = msg_send![class!(NSPopUpButtonCell), alloc];
            let cell: *mut AnyObject = msg_send![cell, initTextCell: &*empty, pullsDown: false];
            let cell = cell.as_ref()?;
            let menu: *mut AnyObject = msg_send![cell, menu];
            let menu = menu.as_ref()?;
            for item in &waiting.items {
                let Some(title) = ns_string(item) else { continue };
                let _: *mut AnyObject = msg_send![
                    menu,
                    addItemWithTitle: &*title,
                    action: Option::<objc2::runtime::Sel>::None,
                    keyEquivalent: &*empty
                ];
            }
            let selected = waiting.selected.map_or(-1, |index| index as isize);
            let () = msg_send![cell, selectItemAtIndex: selected];
            let view = waiting.view.as_ref();
            let flipped: bool = msg_send![view, isFlipped];
            let bounds: Rect = msg_send![view, bounds];
            let place = waiting.place;
            let y = if flipped { place.y } else { bounds.height - place.y - place.height };
            let frame = Rect {
                x: place.x,
                y,
                width: place.width,
                height: place.height,
            };
            let () = msg_send![cell, performClickWithFrame: frame, inView: view];
            let picked: isize = msg_send![cell, indexOfSelectedItem];
            let () = msg_send![cell, release];
            usize::try_from(picked).ok().filter(|&picked| Some(picked) != waiting.selected)
        }
    }
}

#[cfg(windows)]
mod system {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::ffi::c_void;
    use std::ptr;

    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Foundation::{HWND, POINT};
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, KillTimer, MF_CHECKED, MF_STRING, PostMessageW, SetForegroundWindow, SetTimer,
        TPM_LEFTALIGN, TPM_RETURNCMD, TPM_TOPALIGN, TrackPopupMenuEx, WM_NULL,
    };

    use super::{Chosen, Place};

    struct Waiting {
        hwnd: HWND,
        items: Vec<String>,
        selected: Option<usize>,
        place: Place,
        chosen: Chosen,
    }

    thread_local! {
        static WAITING: RefCell<VecDeque<Waiting>> = const { RefCell::new(VecDeque::new()) };
    }

    pub fn pop_up(window: &impl HasWindowHandle, items: Vec<String>, selected: Option<usize>, place: Place, chosen: Chosen) {
        let hwnd = match window.window_handle().map(|handle| handle.as_raw()) {
            Ok(RawWindowHandle::Win32(handle)) => handle.hwnd.get() as *mut c_void,
            _ => return chosen(None),
        };
        WAITING.with(|waiting| {
            waiting.borrow_mut().push_back(Waiting {
                hwnd,
                items,
                selected,
                place,
                chosen,
            });
        });
        // SAFETY: a timer of this thread, with no window, fires once its loop comes round; `open`
        // kills it.
        let timer = unsafe { SetTimer(ptr::null_mut(), 0, 0, Some(open)) };
        if timer == 0 {
            // No timer, so nothing would ever open it: it is taken back and answered now.
            if let Some(waiting) = WAITING.with(|waiting| waiting.borrow_mut().pop_back()) {
                (waiting.chosen)(None);
            }
        }
    }

    unsafe extern "system" fn open(_hwnd: HWND, _message: u32, timer: usize, _time: u32) {
        // SAFETY: the timer is this thread's own, made in `pop_up`.
        unsafe { KillTimer(ptr::null_mut(), timer) };
        let Some(waiting) = WAITING.with(|waiting| waiting.borrow_mut().pop_front()) else {
            return;
        };
        let picked = show(&waiting);
        (waiting.chosen)(picked);
    }

    fn show(waiting: &Waiting) -> Option<usize> {
        let hwnd = waiting.hwnd;
        // SAFETY: the menu is made and destroyed here; each title is NUL-ended UTF-16 that lives
        // through its call. Its items are numbered from 1, as 0 is no pick. The point is converted
        // from the window's points to the screen's pixels for a live window, or the calls fail and
        // nothing is picked.
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return None;
            }
            for (index, item) in waiting.items.iter().enumerate() {
                // One "&" would underline the letter after it, and not be shown.
                let title: Vec<u16> = item.replace('&', "&&").encode_utf16().chain([0]).collect();
                let checked = if Some(index) == waiting.selected { MF_CHECKED } else { 0 };
                AppendMenuW(menu, MF_STRING | checked, index + 1, title.as_ptr());
            }
            let scale = f64::from(GetDpiForWindow(hwnd).max(96)) / 96.0;
            let mut point = POINT {
                x: (waiting.place.x * scale) as i32,
                y: ((waiting.place.y + waiting.place.height) * scale) as i32,
            };
            ClientToScreen(hwnd, &mut point);
            SetForegroundWindow(hwnd);
            let picked = TrackPopupMenuEx(
                menu,
                TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN,
                point.x,
                point.y,
                hwnd,
                ptr::null(),
            );
            DestroyMenu(menu);
            // Without a message after it, a menu closed by a click elsewhere can come back at the next click.
            PostMessageW(hwnd, WM_NULL, 0, 0);
            usize::try_from(picked)
                .ok()?
                .checked_sub(1)
                .filter(|&picked| Some(picked) != waiting.selected)
        }
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod system {
    use raw_window_handle::HasWindowHandle;

    use super::{Chosen, Place};

    pub fn pop_up(_window: &impl HasWindowHandle, _items: Vec<String>, _selected: Option<usize>, _place: Place, chosen: Chosen) {
        chosen(None);
    }
}
