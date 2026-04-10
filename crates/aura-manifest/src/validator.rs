use crate::{AuraManifest, ManifestError};

/// Known system capabilities that intents can request
const KNOWN_CAPABILITIES: &[&str] = &[
    "calendar.read",
    "calendar.write",
    "contacts.read",
    "contacts.write",
    "payment.vault.read",
    "payment.vault.write",
    "location.read",
    "camera.read",
    "microphone.read",
    "files.read",
    "files.write",
    "health.read",
    "notifications.send",
    "clipboard.read",
    "clipboard.write",
];

pub fn validate(manifest: &AuraManifest) -> Result<(), ManifestError> {
    validate_bundle_id(&manifest.app.bundle_id)?;
    validate_intents(manifest)?;
    validate_trust_tier(manifest)?;
    Ok(())
}

fn validate_bundle_id(id: &str) -> Result<(), ManifestError> {
    let parts: Vec<&str> = id.split('.').collect();
    if parts.len() < 3 {
        return Err(ManifestError::InvalidBundleId(id.to_string()));
    }
    for part in &parts {
        if part.is_empty() || !part.chars().all(|c| c.is_alphanumeric() || c == '-') {
            return Err(ManifestError::InvalidBundleId(id.to_string()));
        }
    }
    Ok(())
}

fn validate_intents(manifest: &AuraManifest) -> Result<(), ManifestError> {
    for (intent_name, intent) in &manifest.intents {
        for cap in &intent.requires {
            if !KNOWN_CAPABILITIES.contains(&cap.as_str()) {
                return Err(ManifestError::UnknownCapability(
                    intent_name.clone(),
                    cap.clone(),
                ));
            }
        }
    }
    Ok(())
}

fn validate_trust_tier(manifest: &AuraManifest) -> Result<(), ManifestError> {
    let tier = manifest.trust.min_trust_tier;
    if tier == 0 || tier > 4 {
        return Err(ManifestError::ValidationError(
            format!("min_trust_tier must be 1-4, got {}", tier)
        ));
    }
    Ok(())
}
