//! Stop requests of the app: SIGTERM or, with `MUSIC_TRAINING_LIFELINE=1`, a closed standard
//! input. Before the training a stop ends the process at once, since files are replaced as a
//! whole. The training itself saves its running step first.

use std::{
    io::Read,
    sync::atomic::{AtomicBool, Ordering},
};

pub const EXIT_CODE: i32 = 128 + libc::SIGTERM;

static REQUESTED: AtomicBool = AtomicBool::new(false);
static DEFERRED: AtomicBool = AtomicBool::new(false);

/// Only does what is allowed inside of a signal handler.
extern "C" fn stop(_: i32) {
    REQUESTED.store(true, Ordering::SeqCst);
    if !DEFERRED.load(Ordering::SeqCst) {
        // SAFETY: `_exit` may be called from a signal handler.
        unsafe { libc::_exit(EXIT_CODE) }
    }
}

pub fn listen() {
    // SAFETY: the handler only touches atomics and calls `_exit`.
    unsafe { libc::signal(libc::SIGTERM, stop as *const () as libc::sighandler_t) };
    if std::env::var("MUSIC_TRAINING_LIFELINE").is_ok_and(|value| value == "1") {
        std::thread::spawn(|| {
            let _ = std::io::stdin().read(&mut [0]);
            stop(libc::SIGTERM);
        });
    }
}

/// From now on the training itself notices a stop after a finished step.
pub fn defer() {
    DEFERRED.store(true, Ordering::SeqCst);
}

pub fn requested() -> bool {
    REQUESTED.load(Ordering::SeqCst)
}
