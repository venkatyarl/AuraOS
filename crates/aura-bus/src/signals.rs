//! Simple SIGTERM/SIGINT handler for AuraOS services.
//!
//! Usage:
//!   aura_bus::signals::install_handler();
//!   loop {
//!       if aura_bus::signals::shutdown_requested() { break; }
//!       // do work
//!   }

use std::sync::atomic::{AtomicBool, Ordering};

static SHUTDOWN_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Returns true if SIGTERM or SIGINT has been received.
pub fn shutdown_requested() -> bool {
    SHUTDOWN_REQUESTED.load(Ordering::Relaxed)
}

/// Install SIGTERM and SIGINT handlers.
/// Safe to call once per process.
pub fn install_handler() {
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGTERM, handle_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGINT, handle_signal as *const () as libc::sighandler_t);
    }
}

#[cfg(unix)]
extern "C" fn handle_signal(_sig: libc::c_int) {
    SHUTDOWN_REQUESTED.store(true, Ordering::Relaxed);
}
