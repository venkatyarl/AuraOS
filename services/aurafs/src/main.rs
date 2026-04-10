//! AuraFS daemon — mounts DEFS filesystem at /aurafs using FUSE
//!
//! Usage: aurafs <mountpoint> [--store <path>]
//! Linux only — FUSE is not available on macOS without macFUSE.

#[cfg(target_os = "linux")]
use aurafs::DefsFs;
use aurafs::ParticleStore;
#[cfg(target_os = "linux")]
use fuser::MountOption;
use std::sync::{Arc, Mutex};

fn main() {
    env_logger::init();

    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: aurafs <mountpoint> [--store <path>]");
        eprintln!("Note: FUSE mounting only supported on Linux.");
        std::process::exit(1);
    }

    let mountpoint = &args[1];

    let store_path = args.windows(2)
        .find(|w| w[0] == "--store")
        .map(|w| w[1].clone())
        .unwrap_or_else(|| {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
            format!("{home}/.local/share/aurafs")
        });

    println!("AuraFS starting...");
    println!("  Mountpoint : {mountpoint}");
    println!("  Store      : {store_path}");

    let store = ParticleStore::with_persistence("aura", &store_path)
        .expect("Failed to initialize particle store");

    println!("  Particles  : {}", store.count());

    #[cfg(target_os = "linux")]
    {
        let store = Arc::new(Mutex::new(store));
        let fs = DefsFs::new(Arc::clone(&store));

        let options = vec![
            MountOption::RW,
            MountOption::FSName("aurafs".to_string()),
            MountOption::AutoUnmount,
            MountOption::AllowOther,
        ];

        println!("AuraFS mounted at {mountpoint}");
        fuser::mount2(fs, mountpoint, &options)
            .expect("Failed to mount AuraFS");
    }

    #[cfg(not(target_os = "linux"))]
    {
        eprintln!("FUSE mounting not supported on this platform.");
        eprintln!("AuraFS particle store initialized at {store_path}");
        eprintln!("Build and run on Linux (Aura node) to mount.");
    }
}
