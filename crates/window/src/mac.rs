//! What the macOS halves share: AppKit's geometry, the main thread, a window's `NSWindow` and `NSView`,
//! and strings.

use std::ops::Deref;
use std::ptr::NonNull;

use objc2::encode::{Encode, Encoding};
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// `NSRect`, as AppKit lays it out.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// `NSSize`, as AppKit lays it out.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

const POINT: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
const SIZE: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);

// SAFETY: `Rect` is `#[repr(C)]`, and its fields are those of `CGRect`: a `CGPoint` and a `CGSize`,
// each two doubles, in that order.
unsafe impl Encode for Rect {
    const ENCODING: Encoding = Encoding::Struct("CGRect", &[POINT, SIZE]);
}

// SAFETY: `Size` is `#[repr(C)]`, and its fields are those of `CGSize`: two doubles, in that order.
unsafe impl Encode for Size {
    const ENCODING: Encoding = SIZE;
}

pub fn is_main_thread() -> bool {
    // SAFETY: `+[NSThread isMainThread]` takes nothing and may be asked from any thread.
    unsafe { msg_send![class!(NSThread), isMainThread] }
}

/// The `NSView` of `window`, while it is borrowed, on the main thread only.
pub fn view_of(window: &impl HasWindowHandle) -> Option<NonNull<AnyObject>> {
    let handle = window.window_handle().ok()?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return None;
    };
    is_main_thread().then(|| handle.ns_view.cast())
}

/// Runs `work` with the `NSWindow` of `window`, on the main thread only.
pub fn with_window<T>(window: &impl HasWindowHandle, work: impl FnOnce(&AnyObject) -> T) -> Option<T> {
    let view = view_of(window)?;
    // SAFETY: the handle is borrowed from a live window for the length of this call, so its view is a
    // live `NSView`, and this is the main thread, where AppKit may be called.
    let ns_window: *mut AnyObject = unsafe { msg_send![view.as_ref(), window] };
    // SAFETY: a view's window is null or a live `NSWindow`, owned by AppKit for as long as the view is
    // in it, which is longer than this call.
    let ns_window = unsafe { ns_window.as_ref() }?;
    Some(work(ns_window))
}

/// An `NSString` made here, released when this is dropped.
pub struct NsString(NonNull<AnyObject>);

impl Deref for NsString {
    type Target = AnyObject;

    fn deref(&self) -> &AnyObject {
        // SAFETY: the string is owned by this until it is dropped.
        unsafe { self.0.as_ref() }
    }
}

impl Drop for NsString {
    fn drop(&mut self) {
        // SAFETY: the string was made with `alloc`/`init`, so this owns one reference to it.
        let () = unsafe { msg_send![self.0.as_ref(), release] };
    }
}

/// `NSUTF8StringEncoding`.
const UTF8: usize = 4;

pub fn ns_string(text: &str) -> Option<NsString> {
    // SAFETY: `initWithBytes:length:encoding:` copies `length` bytes from the pointer, which are the
    // whole of `text`, valid UTF-8; it returns nil only when they are not in the encoding.
    let string: *mut AnyObject = unsafe {
        let string: *mut AnyObject = msg_send![class!(NSString), alloc];
        msg_send![string, initWithBytes: text.as_ptr().cast::<std::ffi::c_void>(), length: text.len(), encoding: UTF8]
    };
    NonNull::new(string).map(NsString)
}
