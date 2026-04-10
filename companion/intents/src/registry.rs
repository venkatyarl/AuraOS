//! Capability Registry — tracks what apps/MCPs can do what

use crate::IntentCategory;
use std::collections::HashMap;

/// An app's registered capabilities (what intents it can handle)
#[derive(Debug, Clone)]
pub struct AppCapability {
    /// App bundle ID
    pub bundle_id: String,
    /// Intent action names this app handles (from manifest.aura)
    pub intent_actions: Vec<String>,
    /// Categories this app covers
    pub categories: Vec<IntentCategory>,
    /// MCP endpoint if available (preferred over app)
    pub mcp_endpoint: Option<String>,
    /// MCP method for the primary action
    pub mcp_method: Option<String>,
    /// Whether app exposes a Service Layer (direct call, no UI)
    pub has_service_layer: bool,
    /// Whether app exposes an Intent Layer (headless UI automation)
    pub has_intent_layer: bool,
}

/// Registry of all installed app capabilities
pub struct CapabilityRegistry {
    /// action_name → list of capabilities that can handle it
    by_action: HashMap<String, Vec<AppCapability>>,
    /// category → list of capabilities in that category
    by_category: HashMap<String, Vec<AppCapability>>,
}

impl CapabilityRegistry {
    pub fn new() -> Self {
        Self {
            by_action: HashMap::new(),
            by_category: HashMap::new(),
        }
    }

    /// Register an app's capabilities (called at install time)
    pub fn register(&mut self, cap: AppCapability) {
        for action in &cap.intent_actions {
            self.by_action
                .entry(action.clone())
                .or_default()
                .push(cap.clone());
        }
        for category in &cap.categories {
            self.by_category
                .entry(format!("{:?}", category))
                .or_default()
                .push(cap.clone());
        }
    }

    /// Find capabilities that can handle a specific intent action
    pub fn find_for_intent(&self, action: &str, category: &IntentCategory) -> Vec<&AppCapability> {
        // First: exact action match
        if let Some(caps) = self.by_action.get(action) {
            let mut result: Vec<&AppCapability> = caps.iter().collect();
            // Sort: MCP first, then service layer, then intent layer, then UI
            result.sort_by_key(|c| {
                if c.mcp_endpoint.is_some() { 0 }
                else if c.has_service_layer { 1 }
                else if c.has_intent_layer { 2 }
                else { 3 }
            });
            return result;
        }

        // Fallback: category match
        if let Some(caps) = self.by_category.get(&format!("{:?}", category)) {
            return caps.iter().collect();
        }

        vec![]
    }

    /// Unregister all capabilities for a bundle (at uninstall time)
    pub fn unregister(&mut self, bundle_id: &str) {
        for caps in self.by_action.values_mut() {
            caps.retain(|c| c.bundle_id != bundle_id);
        }
        for caps in self.by_category.values_mut() {
            caps.retain(|c| c.bundle_id != bundle_id);
        }
    }

    pub fn registered_count(&self) -> usize {
        self.by_action.values().map(|v| v.len()).sum()
    }
}

impl Default for CapabilityRegistry {
    fn default() -> Self { Self::new() }
}
