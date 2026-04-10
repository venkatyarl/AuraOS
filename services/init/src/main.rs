//! AuraOS Init — entrypoint
//!
//! Phase 1: run as `aura-init` daemon (not PID 1)
//! Phase 2: replace systemd, run as PID 1

use aura_init::{BootSequence, InitError};
use aura_init::signal;

fn main() {
    env_logger::init();

    println!("AuraOS Init v0.1.0");
    println!("==================");

    // Install signal handlers
    signal::install_signal_handlers();

    // Build and start all services
    let mut supervisor = BootSequence::build();

    log::info!("Starting AuraOS services...");
    if let Err(e) = supervisor.start_all() {
        log::error!("Boot failed: {e}");
        std::process::exit(1);
    }

    let status = supervisor.status();
    log::info!(
        "Boot complete: {}/{} services running",
        status.running,
        status.total
    );

    // Main supervision loop
    loop {
        if signal::shutdown_requested() {
            log::info!("Shutdown requested — stopping all services...");
            supervisor.stop_all();
            log::info!("All services stopped. Goodbye.");
            std::process::exit(0);
        }

        // Check health and restart crashed services (inside supervisor)
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
