//! Signal handling for AuraOS init (PID 1)
//!
//! PID 1 receives all orphaned signals. This module handles:
//! SIGTERM → graceful shutdown
//! SIGINT  → graceful shutdown
//! SIGHUP  → reload config
//! SIGCHLD → child process state change (reap zombies)
//! SIGPWR  → power event (often maps to ctrlaltdel)

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone)]
pub enum SystemSignal {
    Shutdown,
    Reboot,
    Suspend,
    ReloadConfig,
    ChildExited,
    CtrlAltDel,
}

/// Global flags — set by signal handlers, read by supervisor
pub static SHUTDOWN_REQUESTED: AtomicBool = AtomicBool::new(false);
pub static REBOOT_REQUESTED: AtomicBool = AtomicBool::new(false);
pub static CTRLALTDEL_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Install signal handlers for init process.
/// Uses `nix` for type-safe signal handling where possible,
/// but falls back to `libc::signal` for the raw C handlers.
pub fn install_signal_handlers() {
    unsafe {
        // SIGTERM → graceful shutdown
        libc::signal(libc::SIGTERM, handle_sigterm as *const () as libc::sighandler_t);
        // SIGINT → graceful shutdown
        libc::signal(libc::SIGINT, handle_sigint as *const () as libc::sighandler_t);
        // SIGHUP → reload (ignore for now)
        libc::signal(libc::SIGHUP, libc::SIG_IGN);
        // SIGCHLD → reap zombies
        libc::signal(libc::SIGCHLD, handle_sigchld as *const () as libc::sighandler_t);
        // SIGPWR → ctrlaltdel / power event (Linux only)
        #[cfg(target_os = "linux")]
        libc::signal(30, handle_sigpwr as libc::sighandler_t);
    }
    log::info!("Signal handlers installed");
}

/// Reap all zombie children. Call this from the main loop.
pub fn reap_zombies() {
    loop {
        let pid = unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG) };
        if pid <= 0 {
            break;
        }
        log::debug!("Reaped zombie child PID {}", pid);
    }
}

extern "C" fn handle_sigterm(_: libc::c_int) {
    SHUTDOWN_REQUESTED.store(true, Ordering::SeqCst);
}

extern "C" fn handle_sigint(_: libc::c_int) {
    SHUTDOWN_REQUESTED.store(true, Ordering::SeqCst);
}

extern "C" fn handle_sigchld(_: libc::c_int) {
    // Reap as many zombies as possible in the handler
    loop {
        let pid = unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG) };
        if pid <= 0 { break; }
    }
}

#[cfg(target_os = "linux")]
extern "C" fn handle_sigpwr(_: libc::c_int) {
    CTRLALTDEL_REQUESTED.store(true, Ordering::SeqCst);
}

pub fn shutdown_requested() -> bool {
    SHUTDOWN_REQUESTED.load(Ordering::SeqCst)
}

pub fn reboot_requested() -> bool {
    REBOOT_REQUESTED.load(Ordering::SeqCst)
}

pub fn ctrlaltdel_requested() -> bool {
    CTRLALTDEL_REQUESTED.load(Ordering::SeqCst)
}

pub fn clear_shutdown() {
    SHUTDOWN_REQUESTED.store(false, Ordering::SeqCst);
    REBOOT_REQUESTED.store(false, Ordering::SeqCst);
    CTRLALTDEL_REQUESTED.store(false, Ordering::SeqCst);
}
