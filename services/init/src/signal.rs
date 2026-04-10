//! Signal handling for AuraOS init (PID 1)
//!
//! PID 1 receives all orphaned signals. This module handles:
//! SIGTERM → graceful shutdown
//! SIGINT  → graceful shutdown
//! SIGHUP  → reload config
//! SIGCHLD → child process state change

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub enum SystemSignal {
    Shutdown,
    Reboot,
    Suspend,
    ReloadConfig,
    ChildExited,
}

/// Global shutdown flag — set by signal handler, read by supervisor
pub static SHUTDOWN_REQUESTED: AtomicBool = AtomicBool::new(false);
pub static REBOOT_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Install signal handlers for init process
pub fn install_signal_handlers() {
    unsafe {
        // SIGTERM → graceful shutdown
        libc::signal(libc::SIGTERM, handle_sigterm as libc::sighandler_t);
        // SIGINT → graceful shutdown
        libc::signal(libc::SIGINT, handle_sigint as libc::sighandler_t);
        // SIGHUP → reload (ignore for now)
        libc::signal(libc::SIGHUP, libc::SIG_IGN);
        // SIGCHLD → reap zombies
        libc::signal(libc::SIGCHLD, handle_sigchld as libc::sighandler_t);
    }
    log::info!("Signal handlers installed");
}

extern "C" fn handle_sigterm(_: libc::c_int) {
    SHUTDOWN_REQUESTED.store(true, Ordering::SeqCst);
}

extern "C" fn handle_sigint(_: libc::c_int) {
    SHUTDOWN_REQUESTED.store(true, Ordering::SeqCst);
}

extern "C" fn handle_sigchld(_: libc::c_int) {
    // Reap zombie children
    loop {
        let pid = unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG) };
        if pid <= 0 { break; }
    }
}

pub fn shutdown_requested() -> bool {
    SHUTDOWN_REQUESTED.load(Ordering::SeqCst)
}
