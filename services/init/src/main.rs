//! AuraOS Init — entrypoint
//!
//! Phase 1: run as `aura-init` daemon (not PID 1)
//! Phase 2+: replace systemd, run as PID 1

use aura_init::boot_sequence::BootSequence;
use aura_init::ctl::CtlServer;
use aura_init::signal;
use aura_init::supervisor::Supervisor;
use aura_init::InitError;
use std::sync::{Arc, Mutex};

fn main() {
    env_logger::init();

    println!("AuraOS Init v0.1.0");
    println!("==================");

    let is_pid1 = std::process::id() == 1;

    if is_pid1 {
        log::info!("Running as PID 1 — performing system initialization");
        if let Err(e) = pid1_setup() {
            log::error!("PID 1 setup failed: {e}");
            std::process::exit(1);
        }
    } else {
        log::info!("Running as daemon (PID {}) — skipping filesystem setup", std::process::id());
    }

    // Install signal handlers
    signal::install_signal_handlers();

    // Build and start all services
    let supervisor = Arc::new(Mutex::new(BootSequence::build()));

    {
        let mut sup = supervisor.lock().unwrap();
        log::info!("Starting AuraOS services...");
        if let Err(e) = sup.start_all() {
            log::error!("Boot failed: {e}");
            std::process::exit(1);
        }

        let status = sup.status();
        log::info!(
            "Boot complete: {}/{} services running",
            status.running,
            status.total
        );
    }

    // Start control server for aura-initctl
    let ctl_server = CtlServer::new(Arc::clone(&supervisor));
    if let Err(e) = ctl_server.start() {
        log::warn!("Failed to start CtlServer: {e}");
    }

    // Main supervision loop
    let mut last_status_write = std::time::Instant::now();
    loop {
        if signal::shutdown_requested() {
            log::info!("Shutdown requested — stopping all services...");
            handle_shutdown(&supervisor, false);
            return;
        }

        if signal::reboot_requested() {
            log::info!("Reboot requested — stopping all services...");
            handle_shutdown(&supervisor, true);
            return;
        }

        if signal::ctrlaltdel_requested() {
            log::info!("Ctrl-Alt-Del pressed — initiating graceful shutdown...");
            signal::clear_shutdown();
            handle_shutdown(&supervisor, false);
            return;
        }

        // Reap any orphaned/zombie processes (PID 1 responsibility)
        if is_pid1 {
            signal::reap_zombies();
        }

        // Check health and restart crashed services
        {
            let mut sup = supervisor.lock().unwrap();
            sup.tick();
        }

        // Write status file periodically
        if last_status_write.elapsed() >= std::time::Duration::from_secs(2) {
            let _ = ctl_server.write_status_file();
            last_status_write = std::time::Instant::now();
        }

        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

/// PID 1 specific setup: mount essential filesystems, set hostname, etc.
fn pid1_setup() -> Result<(), InitError> {
    mount_essential_filesystems()?;
    set_hostname()?;
    setup_ctrlaltdel()?;
    Ok(())
}

#[cfg(target_os = "linux")]
fn mount_essential_filesystems() -> Result<(), InitError> {
    use nix::mount::{mount, MsFlags};

    // Ensure mountpoints exist
    let mountpoints = ["/proc", "/sys", "/dev", "/run", "/tmp"];
    for mp in &mountpoints {
        if !std::path::Path::new(mp).exists() {
            let _ = std::fs::create_dir_all(mp);
        }
    }

    // /proc
    if let Err(e) = mount(
        Some("proc"),
        "/proc",
        Some("proc"),
        MsFlags::MS_NOSUID | MsFlags::MS_NOEXEC | MsFlags::MS_NODEV,
        None::<&str>,
    ) {
        log::warn!("Failed to mount /proc: {e}");
    } else {
        log::info!("Mounted /proc");
    }

    // /sys
    if let Err(e) = mount(
        Some("sysfs"),
        "/sys",
        Some("sysfs"),
        MsFlags::MS_NOSUID | MsFlags::MS_NOEXEC | MsFlags::MS_NODEV,
        None::<&str>,
    ) {
        log::warn!("Failed to mount /sys: {e}");
    } else {
        log::info!("Mounted /sys");
    }

    // /dev (devtmpfs if available, else tmpfs)
    if let Err(e) = mount(
        Some("devtmpfs"),
        "/dev",
        Some("devtmpfs"),
        MsFlags::MS_NOSUID,
        Some("mode=0755"),
    ) {
        log::warn!("Failed to mount devtmpfs on /dev: {e}, trying tmpfs...");
        if let Err(e2) = mount(
            Some("tmpfs"),
            "/dev",
            Some("tmpfs"),
            MsFlags::MS_NOSUID | MsFlags::MS_STRICTATIME,
            Some("mode=0755"),
        ) {
            log::warn!("Failed to mount tmpfs on /dev: {e2}");
        } else {
            log::info!("Mounted /dev (tmpfs)");
        }
    } else {
        log::info!("Mounted /dev (devtmpfs)");
    }

    // /run
    if let Err(e) = mount(
        Some("tmpfs"),
        "/run",
        Some("tmpfs"),
        MsFlags::MS_NOSUID | MsFlags::MS_NODEV,
        Some("mode=0755"),
    ) {
        log::warn!("Failed to mount /run: {e}");
    } else {
        log::info!("Mounted /run");
    }

    // /tmp
    if let Err(e) = mount(
        Some("tmpfs"),
        "/tmp",
        Some("tmpfs"),
        MsFlags::MS_NOSUID | MsFlags::MS_NODEV,
        None::<&str>,
    ) {
        log::warn!("Failed to mount /tmp: {e}");
    } else {
        log::info!("Mounted /tmp");
    }

    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn mount_essential_filesystems() -> Result<(), InitError> {
    log::warn!("Filesystem mounting is only implemented for Linux");
    Ok(())
}

fn set_hostname() -> Result<(), InitError> {
    let hostname = if let Ok(content) = std::fs::read_to_string("/etc/hostname") {
        content.trim().to_string()
    } else {
        "auraos".to_string()
    };

    match nix::unistd::sethostname(&hostname) {
        Ok(_) => {
            log::info!("Hostname set to: {hostname}");
        }
        Err(e) => {
            log::warn!("Failed to set hostname: {e}");
        }
    }
    Ok(())
}

fn setup_ctrlaltdel() -> Result<(), InitError> {
    #[cfg(target_os = "linux")]
    if std::path::Path::new("/proc/sys/kernel/ctrlaltdel").exists() {
        let _ = std::fs::write("/proc/sys/kernel/ctrlaltdel", b"hard\n");
    }
    Ok(())
}

/// Handle shutdown or reboot sequence.
fn handle_shutdown(supervisor: &Arc<Mutex<Supervisor>>, _reboot: bool) {
    {
        let mut sup = supervisor.lock().unwrap();
        sup.stop_all();
    }
    log::info!("All services stopped.");

    if std::process::id() == 1 {
        log::info!("Syncing filesystems...");
        unsafe { libc::sync() };

        #[cfg(target_os = "linux")]
        {
            log::info!("Unmounting filesystems...");
            let _ = nix::mount::umount("/tmp");
            let _ = nix::mount::umount("/run");

            if _reboot {
                log::info!("Rebooting...");
                let _ = nix::sys::reboot::reboot(nix::sys::reboot::RebootMode::RB_AUTOBOOT);
            } else {
                log::info!("Powering off...");
                let _ = nix::sys::reboot::reboot(nix::sys::reboot::RebootMode::RB_POWER_OFF);
            }
        }
    }

    log::info!("Goodbye.");
    std::process::exit(0);
}
