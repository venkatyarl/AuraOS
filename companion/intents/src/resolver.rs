//! Intent Resolver — parses natural language into structured Intents
//!
//! Phase 1: rule-based keyword matching
//! Phase 4: full LLM-powered NLU via companion/llm

use crate::{Intent, IntentCategory, IntentSource, Entity, EntityKind};

pub struct IntentResolver;

impl IntentResolver {
    /// Parse natural language into a structured Intent
    /// Phase 1: keyword-based. Phase 4: LLM-powered.
    pub fn resolve(text: &str, source: IntentSource) -> Intent {
        let lower = text.to_lowercase();

        // Commerce / booking
        if lower.contains("book") || lower.contains("flight") || lower.contains("buy") || lower.contains("purchase") {
            let mut intent = Intent::new(IntentCategory::Commerce, "book", source)
                .with_raw(text)
                .with_confidence(0.85);

            // Extract service name entities
            for service in &["southwest", "delta", "united", "american airlines", "uber", "lyft"] {
                if lower.contains(service) {
                    intent.entities.push(Entity::new(EntityKind::ServiceName, *service));
                }
            }

            // Extract price constraint
            if let Some(price) = extract_price(&lower) {
                intent.entities.push(Entity::new(EntityKind::Currency, price));
            }

            return intent;
        }

        // Calendar
        if lower.contains("calendar") || lower.contains("schedule") || lower.contains("meeting") || lower.contains("appointment") {
            return Intent::new(IntentCategory::Organization, "calendar_check", source)
                .with_raw(text)
                .with_confidence(0.9);
        }

        // Communication
        if lower.contains("send") || lower.contains("message") || lower.contains("email") || lower.contains("call") {
            return Intent::new(IntentCategory::Communication, "send_message", source)
                .with_raw(text)
                .with_confidence(0.85);
        }

        // Information lookup
        if lower.contains("what") || lower.contains("who") || lower.contains("when") || lower.contains("weather") || lower.contains("show me") {
            return Intent::new(IntentCategory::Information, "lookup", source)
                .with_raw(text)
                .with_confidence(0.75);
        }

        // Settings
        if lower.contains("setting") || lower.contains("turn on") || lower.contains("turn off") || lower.contains("enable") || lower.contains("disable") {
            return Intent::new(IntentCategory::System, "system_setting", source)
                .with_raw(text)
                .with_confidence(0.8);
        }

        // Media
        if lower.contains("play") || lower.contains("music") || lower.contains("video") || lower.contains("watch") {
            return Intent::new(IntentCategory::Entertainment, "play_media", source)
                .with_raw(text)
                .with_confidence(0.85);
        }

        // Default: unknown intent
        Intent::new(IntentCategory::Information, "unknown", source)
            .with_raw(text)
            .with_confidence(0.3)
    }
}

fn extract_price(text: &str) -> Option<String> {
    // Simple regex-free price extraction: look for "$NNN" or "NNN dollars"
    let words: Vec<&str> = text.split_whitespace().collect();
    for (i, word) in words.iter().enumerate() {
        if word.starts_with('$') && word.len() > 1 {
            return Some(word.to_string());
        }
        if (word == &"under" || word == &"less" || word == &"below") {
            if let Some(next) = words.get(i + 1) {
                let cleaned = next.trim_start_matches('$').trim_end_matches(&[',', '.'][..]);
                if cleaned.parse::<f64>().is_ok() {
                    return Some(format!("${}", cleaned));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_flight_booking() {
        let intent = IntentResolver::resolve(
            "Book me a flight on Southwest under $800",
            IntentSource::Voice,
        );
        assert_eq!(intent.category, IntentCategory::Commerce);
        assert!(intent.entities.iter().any(|e| e.value.contains("southwest")));
        assert!(intent.entities.iter().any(|e| e.kind == EntityKind::Currency));
    }

    #[test]
    fn resolves_calendar() {
        let intent = IntentResolver::resolve("What's on my calendar today?", IntentSource::Voice);
        assert_eq!(intent.category, IntentCategory::Organization);
    }

    #[test]
    fn resolves_unknown_gracefully() {
        let intent = IntentResolver::resolve("xyzzy frobnicate the quux", IntentSource::Keyboard);
        assert_eq!(intent.category, IntentCategory::Information);
        assert!(intent.confidence < 0.5);
    }
}
