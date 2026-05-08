//! Log management for AuraOS init
//!
//! Handles log rotation and aggregation from all services.

use std::path::Path;

/// Initialize the log directory structure
pub fn init_logs() -> std::io::Result<()> {
    let log_dir = Path::new("/var/log/auraos");
    std::fs::create_dir_all(log_dir)?;
    Ok(())
}

/// Rotate logs older than a given number of days
pub fn rotate_old_logs(days: u64) -> std::io::Result<()> {
    let log_dir = Path::new("/var/log/auraos");
    if !log_dir.exists() {
        return Ok(());
    }

    let cutoff = std::time::SystemTime::now()
        - std::time::Duration::from_secs(days * 86400);

    for entry in std::fs::read_dir(log_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("log") {
            if let Ok(meta) = entry.metadata() {
                if let Ok(modified) = meta.modified() {
                    if modified < cutoff {
                        let _ = std::fs::remove_file(&path);
                        log::info!("Rotated old log: {}", path.display());
                    }
                }
            }
        }
    }
    Ok(())
}
