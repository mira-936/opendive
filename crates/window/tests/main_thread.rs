//! Work sent to the main thread runs there, and its answer comes back, while the main thread runs
//! its loop as the app's does.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    // Asked from the main thread itself, it runs at once.
    assert_eq!(
        opendive_window::on_main(|| thread::current().name().map(str::to_owned)),
        Some("main".to_owned())
    );

    let done = Arc::new(AtomicBool::new(false));
    let (tell, told) = mpsc::channel();
    let worker = {
        let done = done.clone();
        thread::spawn(move || {
            let on = opendive_window::on_main(|| thread::current().name().map(str::to_owned));
            let gave = opendive_window::on_main(|| 6 * 7);
            tell.send((on, gave)).unwrap();
            done.store(true, Ordering::Relaxed);
        })
    };
    let started = Instant::now();
    while !done.load(Ordering::Relaxed) {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the work sent to the main thread never ran"
        );
        run_loop_once();
    }
    worker.join().unwrap();
    let (on, gave) = told.recv().unwrap();
    if cfg!(target_os = "macos") {
        assert_eq!(on.as_deref(), Some("main"));
    }
    assert_eq!(gave, 42);
    println!("main_thread: ok");
}

/// Lets the main thread take what was sent to it, as the app's loop does.
#[cfg(target_os = "macos")]
fn run_loop_once() {
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFRunLoopDefaultMode: *const std::ffi::c_void;
        fn CFRunLoopRunInMode(mode: *const std::ffi::c_void, seconds: f64, return_after_source: u8) -> i32;
    }
    // SAFETY: the mode is a constant of CoreFoundation, and this is the main thread's own loop.
    unsafe {
        CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.05, 1);
    }
}

#[cfg(not(target_os = "macos"))]
fn run_loop_once() {
    thread::sleep(Duration::from_millis(10));
}
