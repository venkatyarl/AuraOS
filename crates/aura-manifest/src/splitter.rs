//! Bundle Splitter
//!
//! Takes a full manifest and produces the hub manifest.
//! The AuraOS build toolchain uses this to generate both
//! `app.aura` and `app-hub.aura` from a single source.

use crate::AuraManifest;

pub struct SplitResult {
    pub full: AuraManifest,
    pub hub: AuraManifest,
}

/// Split a full manifest into full + hub variants
pub fn split(manifest: AuraManifest) -> SplitResult {
    let hub = manifest.to_hub_manifest();
    SplitResult { full: manifest, hub }
}

/// Determine which layers should be compiled into each binary
pub struct LayerTargets {
    /// Layers for the full bundle (human-centric install)
    pub full_bundle: Vec<Layer>,
    /// Layers for the hub bundle (agent-centric install)
    pub hub_bundle: Vec<Layer>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Layer {
    Ui,
    Intent,
    Service,
    Logic,
    Data,
}

impl LayerTargets {
    pub fn from_manifest(manifest: &AuraManifest) -> Self {
        let mut full_bundle = Vec::new();
        let mut hub_bundle = Vec::new();

        // Full bundle gets everything declared
        if manifest.layers.ui     { full_bundle.push(Layer::Ui); }
        if manifest.layers.intent { full_bundle.push(Layer::Intent); }
        if manifest.layers.service { full_bundle.push(Layer::Service); }
        if manifest.layers.logic  { full_bundle.push(Layer::Logic); }
        if manifest.layers.data   { full_bundle.push(Layer::Data); }

        // Hub bundle never gets UI or Intent
        if manifest.layers.service { hub_bundle.push(Layer::Service); }
        if manifest.layers.logic  { hub_bundle.push(Layer::Logic); }
        if manifest.layers.data   { hub_bundle.push(Layer::Data); }

        Self { full_bundle, hub_bundle }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AuraManifest;

    const EXAMPLE: &str = r#"
[app]
name = "Test App"
bundle_id = "com.test.app"
version = "1.0.0"
signed_by = "test-cert"

[layers]
ui = true
intent = true
service = true
logic = true
data = true

[intents]

[trust]
agent_mode = true
headless_mode = true

[security]

[capabilities]
required = []
optional = []

[bus]
publishes = []
subscribes = []

[fabric]
"#;

    #[test]
    fn split_removes_ui_from_hub() {
        let manifest = AuraManifest::from_str(EXAMPLE).unwrap();
        let targets = LayerTargets::from_manifest(&manifest);
        assert!(targets.full_bundle.contains(&Layer::Ui));
        assert!(targets.full_bundle.contains(&Layer::Intent));
        assert!(!targets.hub_bundle.contains(&Layer::Ui));
        assert!(!targets.hub_bundle.contains(&Layer::Intent));
        assert!(targets.hub_bundle.contains(&Layer::Service));
        assert!(targets.hub_bundle.contains(&Layer::Logic));
        assert!(targets.hub_bundle.contains(&Layer::Data));
    }
}
