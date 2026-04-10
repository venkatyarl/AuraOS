//! AuraOS Intent Router
//!
//! Replaces the traditional app launcher.
//! Users express what they WANT TO DO, not which app to open.
//!
//! "I need to write a letter to Mom" → opens writing surface + contact lookup
//! "Show me my photos from last week" → opens gallery with date filter
//! "Book me a flight on Southwest April 15 under $800" → MCP/Service Layer handles it
//!
//! The router follows the OS decision tree:
//!   MCP available?            → call MCP (no app needed)
//!   Service Layer available?  → call app logic directly
//!   Intent Layer available?   → headless UI automation
//!   Accessibility API         → fallback for legacy apps
//!   Open UI                   → last resort, show app to user

pub mod registry;
pub mod resolver;
pub mod execution;

pub use registry::{AppCapability, CapabilityRegistry};
pub use resolver::IntentResolver;
pub use execution::{ExecutionPlan, ExecutionStep};

/// An intent represents what the user wants to accomplish
#[derive(Debug, Clone)]
pub struct Intent {
    pub category: IntentCategory,
    pub action: String,
    pub entities: Vec<Entity>,
    pub confidence: f32,
    pub source: IntentSource,
    /// Raw natural language (for display and LLM context)
    pub raw_text: Option<String>,
}

impl Intent {
    pub fn new(category: IntentCategory, action: impl Into<String>, source: IntentSource) -> Self {
        Self {
            category,
            action: action.into(),
            entities: Vec::new(),
            confidence: 1.0,
            source,
            raw_text: None,
        }
    }

    pub fn with_entity(mut self, entity: Entity) -> Self {
        self.entities.push(entity);
        self
    }

    pub fn with_confidence(mut self, confidence: f32) -> Self {
        self.confidence = confidence;
        self
    }

    pub fn with_raw(mut self, text: impl Into<String>) -> Self {
        self.raw_text = Some(text.into());
        self
    }

    /// Find entities of a specific kind
    pub fn entities_of(&self, kind: EntityKind) -> Vec<&Entity> {
        self.entities.iter().filter(|e| e.kind == kind).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntentCategory {
    Communication,  // Email, messaging, calls
    Creation,       // Writing, drawing, coding
    Consumption,    // Reading, watching, listening
    Organization,   // Calendar, tasks, files
    Navigation,     // Maps, directions
    Commerce,       // Shopping, payments, booking
    Information,    // Search, lookup, weather
    System,         // Settings, updates, security
    Social,         // Social media, sharing
    Productivity,   // Spreadsheets, documents
    Entertainment,  // Games, media
}

#[derive(Debug, Clone)]
pub struct Entity {
    pub kind: EntityKind,
    pub value: String,
    pub confidence: f32,
}

impl Entity {
    pub fn new(kind: EntityKind, value: impl Into<String>) -> Self {
        Self { kind, value: value.into(), confidence: 1.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityKind {
    Person,
    Place,
    Time,
    Date,
    File,
    App,
    Url,
    Number,
    Currency,
    Genre,
    Topic,
    ServiceName,  // e.g. "Southwest Airlines", "Google Calendar"
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntentSource {
    Voice,
    Keyboard,
    Gesture,
    Gaze,
    Predicted,   // AI predicted this intent from context
    Agent,       // Another agent triggered this intent
}

/// Actions the OS compositor takes in response to a routed intent
#[derive(Debug, Clone)]
pub enum SurfaceAction {
    /// Open an app surface (show UI to user)
    Open(String),
    /// Focus an existing surface
    Focus(String),
    /// Close a surface
    Close(String),
    /// Execute via MCP — no UI shown
    ExecuteMcp { endpoint: String, method: String, params: Vec<(String, String)> },
    /// Execute via app Service Layer — no UI shown
    ExecuteService { bundle_id: String, service_fn: String, params: Vec<(String, String)> },
    /// Execute via headless UI automation
    ExecuteHeadless { bundle_id: String, intent_name: String },
    /// Show result in side panel (agent task complete)
    ShowResult { title: String, content: String },
    /// Show options for user to pick from (agent found multiple choices)
    ShowOptions { title: String, options: Vec<String> },
    /// Show the OS search/command palette
    ShowSearch,
    ShowCommandPalette,
}

/// Route an intent to execution plan — follows the OS decision tree
pub fn route_intent(intent: &Intent, registry: &CapabilityRegistry) -> Vec<SurfaceAction> {
    // Look up capabilities that can handle this intent
    let capabilities = registry.find_for_intent(&intent.action, &intent.category);

    if let Some(cap) = capabilities.first() {
        // Decision tree: MCP → Service Layer → Intent Layer → UI
        if let Some(mcp) = &cap.mcp_endpoint {
            return vec![SurfaceAction::ExecuteMcp {
                endpoint: mcp.clone(),
                method: cap.mcp_method.clone().unwrap_or(intent.action.clone()),
                params: intent.entities.iter()
                    .map(|e| (format!("{:?}", e.kind).to_lowercase(), e.value.clone()))
                    .collect(),
            }];
        }

        if cap.has_service_layer {
            return vec![SurfaceAction::ExecuteService {
                bundle_id: cap.bundle_id.clone(),
                service_fn: intent.action.clone(),
                params: intent.entities.iter()
                    .map(|e| (format!("{:?}", e.kind).to_lowercase(), e.value.clone()))
                    .collect(),
            }];
        }

        if cap.has_intent_layer {
            return vec![SurfaceAction::ExecuteHeadless {
                bundle_id: cap.bundle_id.clone(),
                intent_name: intent.action.clone(),
            }];
        }

        // Fall through to UI
        return vec![SurfaceAction::Open(cap.bundle_id.clone())];
    }

    // No registered capability — fall back to category-based routing
    match intent.category {
        IntentCategory::Communication => vec![SurfaceAction::Open("messaging".into())],
        IntentCategory::Creation       => vec![SurfaceAction::Open("editor".into())],
        IntentCategory::Information    => vec![SurfaceAction::Open("search".into())],
        IntentCategory::System         => vec![SurfaceAction::Open("settings".into())],
        IntentCategory::Commerce       => vec![SurfaceAction::ShowSearch],
        _                              => vec![SurfaceAction::ShowCommandPalette],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{AppCapability, CapabilityRegistry};

    #[test]
    fn routes_to_mcp_first() {
        let mut registry = CapabilityRegistry::new();
        registry.register(AppCapability {
            bundle_id: "com.southwest.flights".to_string(),
            intent_actions: vec!["search_flights".to_string()],
            categories: vec![IntentCategory::Commerce],
            mcp_endpoint: Some("https://api.southwest.com/mcp".to_string()),
            mcp_method: Some("flights.search".to_string()),
            has_service_layer: true,
            has_intent_layer: true,
        });

        let intent = Intent::new(IntentCategory::Commerce, "search_flights", IntentSource::Voice);
        let actions = route_intent(&intent, &registry);

        assert!(matches!(actions.first(), Some(SurfaceAction::ExecuteMcp { .. })));
    }

    #[test]
    fn falls_back_to_service_when_no_mcp() {
        let mut registry = CapabilityRegistry::new();
        registry.register(AppCapability {
            bundle_id: "com.notes.app".to_string(),
            intent_actions: vec!["create_note".to_string()],
            categories: vec![IntentCategory::Creation],
            mcp_endpoint: None,
            mcp_method: None,
            has_service_layer: true,
            has_intent_layer: false,
        });

        let intent = Intent::new(IntentCategory::Creation, "create_note", IntentSource::Keyboard);
        let actions = route_intent(&intent, &registry);

        assert!(matches!(actions.first(), Some(SurfaceAction::ExecuteService { .. })));
    }

    #[test]
    fn unknown_intent_shows_palette() {
        let registry = CapabilityRegistry::new();
        let intent = Intent::new(IntentCategory::Entertainment, "play_unknown", IntentSource::Voice);
        let actions = route_intent(&intent, &registry);
        assert!(matches!(actions.first(), Some(SurfaceAction::ShowCommandPalette)));
    }
}
