//! aura-install — AuraOS bundle installer CLI
//!
//! Usage:
//!   aura-install install <bundle-dir>   [--user] [--force]
//!   aura-install remove  <bundle-id>
//!   aura-install list    [--system | --user | --hub]
//!   aura-install info    <bundle-id>

use aura_bundle::{
    BundleError, InstallTarget,
    installer::{BundleInstaller, InstallOptions},
    registry::BundleRegistry,
};

fn main() {
    env_logger::init();

    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        print_usage();
        std::process::exit(1);
    }

    let result = match args[1].as_str() {
        "install" => cmd_install(&args[2..]),
        "remove" | "uninstall" => cmd_remove(&args[2..]),
        "list" => cmd_list(&args[2..]),
        "info" => cmd_info(&args[2..]),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            print_usage();
            std::process::exit(1);
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn cmd_install(args: &[String]) -> Result<(), BundleError> {
    if args.is_empty() {
        eprintln!("Usage: aura-install install <bundle-dir> [--user] [--force]");
        return Ok(());
    }

    let bundle_dir = &args[0];
    let user_install = args.iter().any(|a| a == "--user");
    let force = args.iter().any(|a| a == "--force");

    let opts = InstallOptions {
        target: if user_install { InstallTarget::User } else { InstallTarget::System },
        force,
        install_hub_variant: true,
    };

    println!("Installing bundle from: {bundle_dir}");
    println!(
        "  Target: {}",
        if user_install { "user" } else { "system" }
    );

    let installer = BundleInstaller::new(opts);
    let result = installer.install_dir(bundle_dir)?;

    println!("  ✓ Installed: {} v{}", result.bundle_id, result.version);
    println!("  ✓ Location:  {}", result.install_path.display());
    if let Some(prev) = result.upgraded_from {
        println!("  ↑ Upgraded from: {prev}");
    }
    Ok(())
}

fn cmd_remove(args: &[String]) -> Result<(), BundleError> {
    if args.is_empty() {
        eprintln!("Usage: aura-install remove <bundle-id>");
        return Ok(());
    }

    let bundle_id = &args[0];
    let user_remove = args.iter().any(|a| a == "--user");

    let opts = InstallOptions {
        target: if user_remove { InstallTarget::User } else { InstallTarget::System },
        ..Default::default()
    };

    let installer = BundleInstaller::new(opts);
    installer.uninstall(bundle_id)?;

    println!("  ✓ Removed: {bundle_id}");
    Ok(())
}

fn cmd_list(args: &[String]) -> Result<(), BundleError> {
    let target = if args.iter().any(|a| a == "--user") {
        InstallTarget::User
    } else if args.iter().any(|a| a == "--hub") {
        InstallTarget::Hub
    } else {
        InstallTarget::System
    };

    let registry = BundleRegistry::load(target.base_dir())?;
    let bundles = registry.list();

    if bundles.is_empty() {
        println!("No bundles installed.");
        return Ok(());
    }

    println!("{:<40} {:<12} {:<8} {:<8}", "BUNDLE ID", "VERSION", "HAS UI", "HAS HUB");
    println!("{}", "-".repeat(72));
    for b in bundles {
        println!(
            "{:<40} {:<12} {:<8} {:<8}",
            b.bundle_id,
            b.version,
            if b.has_ui { "yes" } else { "no" },
            if b.has_hub { "yes" } else { "no" },
        );
    }
    Ok(())
}

fn cmd_info(args: &[String]) -> Result<(), BundleError> {
    if args.is_empty() {
        eprintln!("Usage: aura-install info <bundle-id>");
        return Ok(());
    }

    let bundle_id = &args[0];
    let registry = BundleRegistry::load(InstallTarget::System.base_dir())?;

    if let Some(b) = registry.get(bundle_id) {
        println!("Bundle: {}", b.bundle_id);
        println!("  Name:    {}", b.display_name);
        println!("  Version: {}", b.version);
        println!("  Target:  {}", b.install_target);
        println!("  Path:    {}", b.install_path.display());
        println!("  Has UI:  {}", b.has_ui);
        println!("  Has Hub: {}", b.has_hub);
        println!("  Hash:    {}", b.content_hash);
    } else {
        println!("Bundle '{}' is not installed.", bundle_id);
    }

    Ok(())
}

fn print_usage() {
    println!("aura-install — AuraOS bundle installer");
    println!();
    println!("Usage:");
    println!("  aura-install install <bundle-dir> [--user] [--force]");
    println!("  aura-install remove  <bundle-id>  [--user]");
    println!("  aura-install list    [--user | --hub]");
    println!("  aura-install info    <bundle-id>");
}
