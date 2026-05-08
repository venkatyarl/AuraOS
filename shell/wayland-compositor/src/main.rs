//! AuraOS Wayland Compositor
//!
//! A Smithay-based Wayland compositor that replaces Mutter/GNOME Shell.
//!
//! Modes:
//!   --headless   Wayland socket only, no display (default, for testing)
//!   --nested     Run inside another Wayland compositor or X11
//!   --drm        Direct DRM/KMS output (ThinkPad hardware)

mod backend;
#[cfg(all(target_os = "linux", feature = "drm"))]
mod drm_backend;
mod nested;
mod state;
mod xwayland;

use state::AuraCompositorState;
use std::sync::atomic::{AtomicBool, Ordering};
use wayland_server::Display;

static RUNNING: AtomicBool = AtomicBool::new(true);

fn main() {
    env_logger::init();

    let args: Vec<String> = std::env::args().collect();
    let nested_mode = args.iter().any(|a| a == "--nested");
    let drm_mode = args.iter().any(|a| a == "--drm");

    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║  AuraOS Wayland Compositor                                   ║");
    println!("║  Replaces: Mutter / GNOME Shell / sway / dwl                ║");
    println!("╚══════════════════════════════════════════════════════════════╝");

    // Probe DRM for info
    #[cfg(target_os = "linux")]
    {
        match probe_drm_devices() {
            Ok(devices) => {
                log::info!("Found {} DRM device(s)", devices.len());
                for dev in &devices {
                    log::info!("  DRM: {} — {}", dev.path, dev.name);
                    for output in &dev.outputs {
                        log::info!("    Output: {} {}x{}@{}Hz (connected={})",
                            output.name, output.width, output.height,
                            output.refresh_hz, output.connected);
                    }
                }
            }
            Err(e) => log::warn!("DRM probe failed (expected in Docker/X11): {}", e),
        }
    }

    if drm_mode {
        #[cfg(target_os = "linux")]
        {
            #[cfg(feature = "drm")]
            run_drm();
            #[cfg(not(feature = "drm"))]
            {
                eprintln!("Error: DRM backend requires the `drm` feature.");
                eprintln!("       Rebuild with: cargo build --features drm");
                std::process::exit(1);
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            eprintln!("Error: DRM backend is only supported on Linux.");
            std::process::exit(1);
        }
    } else if nested_mode {
        run_nested();
    } else {
        run_headless();
    }
}

fn run_headless() {
    log::info!("Starting headless backend");
    let backend = match backend::Backend::new_headless() {
        Ok(b) => b,
        Err(e) => {
            log::error!("Failed to create headless backend: {}", e);
            std::process::exit(1);
        }
    };

    let display_handle = backend.display.handle().clone();
    let state = AuraCompositorState::new(display_handle);

    setup_signal_handlers();
    log::info!("[compositor] Ready. Waiting for Wayland clients...");

    if let Err(e) = backend.run(state) {
        log::error!("Compositor error: {}", e);
        std::process::exit(1);
    }
}

#[cfg(all(target_os = "linux", feature = "drm"))]
fn run_drm() {
    log::info!("Starting DRM backend");

    let backend = match drm_backend::DrmBackend::new() {
        Ok(b) => b,
        Err(e) => {
            log::error!("Failed to create DRM backend: {}", e);
            std::process::exit(1);
        }
    };

    let display_handle = backend.display.handle().clone();
    let state = AuraCompositorState::new(display_handle);

    setup_signal_handlers();
    log::info!("[compositor] Ready. DRM output active.");

    if let Err(e) = backend.run(state) {
        log::error!("DRM compositor error: {}", e);
        std::process::exit(1);
    }
}

fn run_nested() {
    log::info!("Starting nested backend (winit window)");

    let display: Display<AuraCompositorState> = match Display::new() {
        Ok(d) => d,
        Err(e) => {
            log::error!("Failed to create display: {}", e);
            std::process::exit(1);
        }
    };

    let display_handle = display.handle();
    let state = AuraCompositorState::new(display_handle);

    // Spawn XWayland (disabled in nested mode — needs calloop for WM startup)
    // XWayland is enabled in headless mode via backend.rs
    log::info!("[compositor] XWayland: disabled in nested mode");

    let nested = match nested::NestedBackend::new() {
        Ok(b) => b,
        Err(e) => {
            log::error!("Failed to create nested backend: {}", e);
            std::process::exit(1);
        }
    };

    log::info!("[compositor] Window size: {:?}", nested.window_size());
    log::info!("[compositor] WAYLAND_DISPLAY=aura-nested");

    if let Err(e) = nested.run(display, state) {
        log::error!("Nested compositor error: {}", e);
        std::process::exit(1);
    }
}

fn setup_signal_handlers() {
    unsafe {
        libc::signal(libc::SIGINT, handle_signal as *const () as usize);
        libc::signal(libc::SIGTERM, handle_signal as *const () as usize);
    }
}

extern "C" fn handle_signal(_sig: libc::c_int) {
    log::info!("[compositor] Shutdown signal received");
    RUNNING.store(false, Ordering::SeqCst);
}

// ── DRM probing ──────────────────────────────────────────────────────────────

#[cfg(target_os = "linux")]
#[derive(Debug)]
struct DrmOutput {
    name: String,
    width: u32,
    height: u32,
    refresh_hz: u32,
    connected: bool,
}

#[cfg(target_os = "linux")]
#[derive(Debug)]
struct DrmDevice {
    path: String,
    name: String,
    outputs: Vec<DrmOutput>,
}

#[cfg(target_os = "linux")]
fn probe_drm_devices() -> Result<Vec<DrmDevice>, Box<dyn std::error::Error>> {
    let mut devices = vec![];
    let drm_dir = std::path::Path::new("/dev/dri");
    if !drm_dir.exists() {
        return Err("/dev/dri not found".into());
    }

    for entry in std::fs::read_dir(drm_dir)?.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("card") && !name.contains('-') {
            let path = entry.path().to_string_lossy().to_string();
            let card_num = name.trim_start_matches("card");
            let sysfs_card = format!("/sys/class/drm/card{}", card_num);

            let mut outputs = vec![];
            if let Ok(entries) = std::fs::read_dir(&sysfs_card) {
                for conn in entries.filter_map(|e| e.ok()) {
                    let conn_name = conn.file_name().to_string_lossy().to_string();
                    if conn_name.contains("-") {
                        let status_path = conn.path().join("status");
                        let connected = std::fs::read_to_string(&status_path)
                            .map(|s| s.trim() == "connected")
                            .unwrap_or(false);

                        let modes_path = conn.path().join("modes");
                        let (width, height, refresh) = if let Ok(modes) = std::fs::read_to_string(&modes_path) {
                            parse_first_mode(&modes)
                        } else {
                            (1920, 1080, 60)
                        };

                        outputs.push(DrmOutput {
                            name: conn_name.split('-').nth(1).unwrap_or("unknown").to_string(),
                            width,
                            height,
                            refresh_hz: refresh,
                            connected,
                        });
                    }
                }
            }
            devices.push(DrmDevice { path, name, outputs });
        }
    }
    Ok(devices)
}

#[cfg(target_os = "linux")]
fn parse_first_mode(modes: &str) -> (u32, u32, u32) {
    for line in modes.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            if let (Ok(w), Ok(h)) = (parts[0].parse(), parts[1].parse()) {
                let refresh = parts[2].trim_end_matches("Hz").parse().unwrap_or(60);
                return (w, h, refresh);
            }
        }
    }
    (1920, 1080, 60)
}
