//! aura-unpack — Extract and verify a .aura bundle.
//!
//! Usage:
//!   aura-unpack <bundle.aura> <output-dir> [--skip-verify]

use aura_pack::{unpack_bundle, UnpackOptions};
use std::env;
use std::path::PathBuf;

fn main() {
    env_logger::init();
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: aura-unpack <bundle.aura> <output-dir> [--skip-verify]");
        std::process::exit(1);
    }

    let bundle = PathBuf::from(&args[1]);
    let output = PathBuf::from(&args[2]);

    let mut opts = UnpackOptions::default();
    if args.iter().any(|a| a == "--skip-verify") {
        opts.verify_signature = false;
        opts.require_signature = false;
    }

    if !bundle.exists() {
        eprintln!("Error: bundle does not exist: {}", bundle.display());
        std::process::exit(1);
    }

    println!("Unpacking {} → {}", bundle.display(), output.display());

    match unpack_bundle(&bundle, &output, &opts) {
        Ok(result) => {
            println!("✓ Unpacked successfully");
            println!("  Manifest: {} bytes", result.manifest.len());
            if let Some(valid) = result.sig_valid {
                println!("  Signature: {}", if valid { "✓ valid" } else { "✗ INVALID" });
            } else {
                println!("  Signature: none");
            }
            if let Some(meta) = result.metadata {
                if let Some(date) = meta.get("pack_date").and_then(|v| v.as_str()) {
                    println!("  Pack date: {}", date);
                }
            }
        }
        Err(e) => {
            eprintln!("Unpack failed: {}", e);
            std::process::exit(1);
        }
    }
}
