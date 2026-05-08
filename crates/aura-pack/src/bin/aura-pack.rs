//! aura-pack — Build a signed .aura bundle from a directory.
//!
//! Usage:
//!   aura-pack <source-dir> <output.aura> [--sign-key <path>]

use aura_pack::{pack_directory, PackOptions};
use std::env;
use std::path::PathBuf;

fn main() {
    env_logger::init();
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: aura-pack <source-dir> <output.aura> [--sign-key <path>] [--compression <0-22>]");
        std::process::exit(1);
    }

    let source = PathBuf::from(&args[1]);
    let output = PathBuf::from(&args[2]);

    let mut opts = PackOptions::default();
    let mut i = 3;
    while i < args.len() {
        match args[i].as_str() {
            "--sign-key" => {
                i += 1;
                if i < args.len() {
                    opts.signing_key_path = Some(PathBuf::from(&args[i]));
                }
            }
            "--compression" => {
                i += 1;
                if i < args.len() {
                    if let Ok(level) = args[i].parse::<i32>() {
                        opts.compression_level = level.clamp(0, 22);
                    }
                }
            }
            "--no-source-hash" => {
                opts.include_source_hash = false;
            }
            _ => {}
        }
        i += 1;
    }

    if !source.exists() || !source.is_dir() {
        eprintln!("Error: source directory does not exist: {}", source.display());
        std::process::exit(1);
    }

    if let Some(ref key_path) = opts.signing_key_path {
        println!("Signing key: {}", key_path.display());
    }
    println!("Packing {} → {}", source.display(), output.display());

    match pack_directory(&source, &output, &opts) {
        Ok(()) => {
            let size = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0);
            println!("✓ Bundle created: {} ({} bytes)", output.display(), size);
        }
        Err(e) => {
            eprintln!("Pack failed: {}", e);
            std::process::exit(1);
        }
    }
}
