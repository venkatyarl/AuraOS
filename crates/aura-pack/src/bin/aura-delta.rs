//! aura-delta — Generate and apply delta patches between .aura bundle versions.
//!
//! Usage:
//!   aura-delta generate <old-dir> <new-dir> <patch.json>
//!   aura-delta apply <old-dir> <patch.json> <output-dir>

use aura_pack::delta::{DeltaPatch, DeltaPatcher};
use std::env;
use std::path::PathBuf;

fn main() {
    env_logger::init();
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage:");
        eprintln!("  aura-delta generate <old-dir> <new-dir> <patch.json>");
        eprintln!("  aura-delta apply <old-dir> <patch.json> <output-dir>");
        std::process::exit(1);
    }

    match args[1].as_str() {
        "generate" => {
            if args.len() < 5 {
                eprintln!("Usage: aura-delta generate <old-dir> <new-dir> <patch.json>");
                std::process::exit(1);
            }
            let old_dir = PathBuf::from(&args[2]);
            let new_dir = PathBuf::from(&args[3]);
            let patch_path = PathBuf::from(&args[4]);

            // Try to read versions from manifest
            let old_version = read_version(&old_dir).unwrap_or_else(|| "unknown".into());
            let new_version = read_version(&new_dir).unwrap_or_else(|| "unknown".into());

            println!(
                "Generating delta: {} → {}",
                old_dir.display(),
                new_dir.display()
            );

            let patch = DeltaPatcher::generate(&old_dir, &new_dir, &old_version, &new_version)
                .expect("delta generation failed");

            let json = serde_json::to_string_pretty(&patch).expect("serialize failed");
            std::fs::write(&patch_path, json).expect("write failed");

            let patch_size = std::fs::metadata(&patch_path).map(|m| m.len()).unwrap_or(0);
            println!("✓ Patch written: {} ({} bytes)", patch_path.display(), patch_size);
            println!("  Instructions: {}", patch.instructions.len());
            let copies = patch.instructions.iter().filter(|i| matches!(i, aura_pack::delta::DeltaInstruction::Copy { .. })).count();
            let replaces = patch.instructions.iter().filter(|i| matches!(i, aura_pack::delta::DeltaInstruction::Replace { .. })).count();
            let adds = patch.instructions.iter().filter(|i| matches!(i, aura_pack::delta::DeltaInstruction::Add { .. })).count();
            let deletes = patch.instructions.iter().filter(|i| matches!(i, aura_pack::delta::DeltaInstruction::Delete { .. })).count();
            println!("  Copy: {} | Replace: {} | Add: {} | Delete: {}", copies, replaces, adds, deletes);
        }
        "apply" => {
            if args.len() < 5 {
                eprintln!("Usage: aura-delta apply <old-dir> <patch.json> <output-dir>");
                std::process::exit(1);
            }
            let old_dir = PathBuf::from(&args[2]);
            let patch_path = PathBuf::from(&args[3]);
            let output_dir = PathBuf::from(&args[4]);

            let json = std::fs::read_to_string(&patch_path).expect("read patch failed");
            let patch: DeltaPatch = serde_json::from_str(&json).expect("parse patch failed");

            println!("Applying patch to {}", old_dir.display());
            DeltaPatcher::apply(&old_dir, &patch, &output_dir).expect("apply failed");
            println!("✓ Output written to {}", output_dir.display());
        }
        cmd => {
            eprintln!("Unknown command: {}", cmd);
            std::process::exit(1);
        }
    }
}

fn read_version(dir: &std::path::Path) -> Option<String> {
    let manifest = std::fs::read_to_string(dir.join("manifest.aura")).ok()?;
    let parsed: toml::Value = toml::from_str(&manifest).ok()?;
    parsed
        .get("app")
        .and_then(|a| a.get("version"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}
