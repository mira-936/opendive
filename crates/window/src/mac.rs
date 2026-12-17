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

#[repr(C)]
struct DispatchQueue {
    _private: [u8; 0],
}

unsafe extern "C" {
    /// The main queue, which runs on the main thread from its loop.
    static _dispatch_main_q: DispatchQueue;
    fn dispatch_sync_f(queue: *const DispatchQueue, context: *mut std::ffi::c_void, work: extern "C" fn(*mut std::ffi::c_void));
}

/// See [`crate::on_main`].
pub fn on_main<R: Send, F: FnOnce() -> R + Send>(work: F) -> R {
    if is_main_thread() {
        return work();
    }
    /// The work, and then what it gave.
    struct Job<F, R> {
        work: Option<F>,
        gave: Option<R>,
    }
    extern "C" fn run<F: FnOnce() -> R, R>(context: *mut std::ffi::c_void) {
        // SAFETY: `context` is the `Job` below, which outlives the wait for this call.
        let job = unsafe { &mut *context.cast::<Job<F, R>>() };
        if let Some(work) = job.work.take() {
            // A panic must not cross into libdispatch: it is kept as nothing given, and raised again
            // on the thread that asked.
            job.gave = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).ok();
        }
    }
    let mut job = Job {
        work: Some(work),
        gave: None,
    };
    // SAFETY: the main queue is a static of libdispatch, and `dispatch_sync_f` returns only after
    // `run` has run, so `job` is alive for all of it. This thread is not the main thread, so the
    // wait cannot be on itself.
    unsafe {
        dispatch_sync_f(&raw const _dispatch_main_q, (&raw mut job).cast(), run::<F, R>);
    }
    match job.gave {
        Some(gave) => gave,
        None => panic!("work on the main thread panicked"),
    }
}
