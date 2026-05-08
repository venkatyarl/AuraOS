//! Intent Resolver — parses natural language into structured Intents
//!
//! Phase 1: rule-based keyword matching
//! Phase 4: full LLM-powered NLU via companion/llm

use crate::{Intent, IntentCategory, IntentSource, Entity, EntityKind};

pub struct IntentResolver;

impl IntentResolver {
    /// Parse natural language into a structured Intent
    pub fn resolve(text: &str, source: IntentSource) -> Intent {
        let lower = text.to_lowercase();

        // ── Display ───────────────────────────────────────────────────────────
        if matches_any(&lower, &["brightness", "dim the screen", "brighten the screen", "make it brighter", "make the screen brighter", "make it darker", "make the screen darker"]) {
            return Intent::new(IntentCategory::System, "set_brightness", source).with_raw(text).with_confidence(0.95);
        }
        if matches_any(&lower, &["night mode", "night light", "dark mode", "blue light", "eye comfort"]) {
            return Intent::new(IntentCategory::System, "set_night_mode", source).with_raw(text).with_confidence(0.95);
        }

        // ── Audio ─────────────────────────────────────────────────────────────
        if matches_any(&lower, &["volume", "louder", "quieter", "turn up the volume", "turn down the volume", "make it louder", "make it quieter"]) {
            return Intent::new(IntentCategory::System, "set_volume", source).with_raw(text).with_confidence(0.95);
        }
        if matches_any(&lower, &["mute", "unmute", "turn off sound", "turn on sound", "silence"]) {
            if lower.contains("unmute") || lower.contains("turn on") {
                return Intent::new(IntentCategory::System, "set_volume", source).with_raw(text).with_confidence(0.95);
            }
            return Intent::new(IntentCategory::System, "set_volume", source).with_raw(text).with_confidence(0.95);
        }

        // ── Network ───────────────────────────────────────────────────────────
        if matches_any(&lower, &["connect to wifi", "join wifi", "wifi connect", "connect to network"]) {
            return Intent::new(IntentCategory::System, "connect_wifi", source).with_raw(text).with_confidence(0.92);
        }
        if matches_any(&lower, &["disconnect wifi", "turn off wifi", "disable wifi"]) {
            return Intent::new(IntentCategory::System, "disconnect_wifi", source).with_raw(text).with_confidence(0.92);
        }
        if matches_any(&lower, &["scan wifi", "find networks", "available networks", "wifi networks"]) {
            return Intent::new(IntentCategory::System, "scan_wifi", source).with_raw(text).with_confidence(0.92);
        }
        if matches_any(&lower, &["wifi status", "network status", "am i connected"]) {
            return Intent::new(IntentCategory::Information, "query_wifi", source).with_raw(text).with_confidence(0.92);
        }

        // ── Bluetooth ─────────────────────────────────────────────────────────
        if matches_any(&lower, &["bluetooth scan", "find bluetooth", "scan for bluetooth", "scan for devices", "pair bluetooth"]) {
            return Intent::new(IntentCategory::System, "bluetooth_scan", source).with_raw(text).with_confidence(0.92);
        }
        if matches_any(&lower, &["connect bluetooth", "pair with", "bluetooth connect"]) {
            return Intent::new(IntentCategory::System, "bluetooth_connect", source).with_raw(text).with_confidence(0.92);
        }
        if matches_any(&lower, &["disconnect bluetooth", "unpair", "bluetooth disconnect"]) {
            return Intent::new(IntentCategory::System, "bluetooth_disconnect", source).with_raw(text).with_confidence(0.92);
        }

        // ── Notifications ─────────────────────────────────────────────────────
        if matches_any(&lower, &["do not disturb", "dnd", "quiet mode", "silent mode", "focus mode"]) {
            return Intent::new(IntentCategory::System, "do_not_disturb", source).with_raw(text).with_confidence(0.92);
        }
        if matches_any(&lower, &["clear notifications", "dismiss notifications", "clear all notifications"]) {
            return Intent::new(IntentCategory::System, "clear_notifications", source).with_raw(text).with_confidence(0.92);
        }
        if matches_any(&lower, &["notify me", "send notification", "remind me to"]) {
            return Intent::new(IntentCategory::System, "show_notification", source).with_raw(text).with_confidence(0.88);
        }

        // ── Power ─────────────────────────────────────────────────────────────
        if matches_any(&lower, &["battery", "how much charge", "power left", "how much battery"]) {
            return Intent::new(IntentCategory::Information, "query_battery", source).with_raw(text).with_confidence(0.95);
        }
        if matches_any(&lower, &["power profile", "performance mode", "battery saver", "save battery"]) {
            return Intent::new(IntentCategory::System, "set_power_profile", source).with_raw(text).with_confidence(0.90);
        }

        // ── Screen / Idle ─────────────────────────────────────────────────────
        if matches_any(&lower, &["lock screen", "lock the screen", "screen lock"]) {
            return Intent::new(IntentCategory::System, "lock_screen", source).with_raw(text).with_confidence(0.95);
        }
        if matches_any(&lower, &["idle timeout", "screen timeout", "auto lock", "sleep after"]) {
            return Intent::new(IntentCategory::System, "configure_idle", source).with_raw(text).with_confidence(0.88);
        }

        // ── Clipboard ─────────────────────────────────────────────────────────
        if matches_any(&lower, &["copy to clipboard", "copy this", "put this on clipboard"]) {
            return Intent::new(IntentCategory::System, "copy_to_clipboard", source).with_raw(text).with_confidence(0.88);
        }

        // ── System queries ────────────────────────────────────────────────────
        if matches_any(&lower, &["what time", "current time", "what's the time"]) {
            return Intent::new(IntentCategory::Information, "query_time", source).with_raw(text).with_confidence(0.95);
        }
        if matches_any(&lower, &["what day", "what date", "today's date", "what's today"]) {
            return Intent::new(IntentCategory::Information, "query_date", source).with_raw(text).with_confidence(0.95);
        }
        if matches_any(&lower, &["uptime", "how long running", "system uptime"]) {
            return Intent::new(IntentCategory::Information, "query_uptime", source).with_raw(text).with_confidence(0.92);
        }
        if matches_any(&lower, &["how hot", "temperature", "thermal", "cpu temp"]) {
            return Intent::new(IntentCategory::Information, "query_thermal", source).with_raw(text).with_confidence(0.92);
        }
        if matches_any(&lower, &["display status", "screen info", "resolution", "monitor info"]) {
            return Intent::new(IntentCategory::Information, "query_display", source).with_raw(text).with_confidence(0.90);
        }
        if matches_any(&lower, &["audio status", "volume level", "sound status"]) {
            return Intent::new(IntentCategory::Information, "query_audio", source).with_raw(text).with_confidence(0.90);
        }
        if matches_any(&lower, &["bluetooth status", "paired devices", "bluetooth info"]) {
            return Intent::new(IntentCategory::Information, "query_bluetooth", source).with_raw(text).with_confidence(0.90);
        }
        if matches_any(&lower, &["usb devices", "what usb", "list usb", "connected drives"]) {
            return Intent::new(IntentCategory::Information, "query_usb", source).with_raw(text).with_confidence(0.90);
        }
        if matches_any(&lower, &["installed apps", "what apps", "list apps", "bundles"]) {
            return Intent::new(IntentCategory::Information, "query_bundles", source).with_raw(text).with_confidence(0.90);
        }
        if matches_any(&lower, &["check updates", "update status", "any updates", "system update"]) {
            return Intent::new(IntentCategory::Information, "query_updates", source).with_raw(text).with_confidence(0.90);
        }
        if matches_any(&lower, &["ai status", "which model", "llm status", "model loaded"]) {
            return Intent::new(IntentCategory::Information, "query_llm", source).with_raw(text).with_confidence(0.90);
        }
        if matches_any(&lower, &["power status", "check power", "power info"]) {
            return Intent::new(IntentCategory::Information, "query_power", source).with_raw(text).with_confidence(0.90);
        }

        // ── Commerce / booking ────────────────────────────────────────────────
        if lower.contains("book") || lower.contains("flight") || lower.contains("buy") || lower.contains("purchase") {
            let mut intent = Intent::new(IntentCategory::Commerce, "book", source).with_raw(text).with_confidence(0.85);
            for service in &["southwest", "delta", "united", "american airlines", "uber", "lyft"] {
                if lower.contains(service) { intent.entities.push(Entity::new(EntityKind::ServiceName, *service)); }
            }
            if let Some(price) = extract_price(&lower) { intent.entities.push(Entity::new(EntityKind::Currency, price)); }
            return intent;
        }

        // ── Calendar ──────────────────────────────────────────────────────────
        if lower.contains("calendar") || lower.contains("schedule") || lower.contains("meeting") || lower.contains("appointment") {
            return Intent::new(IntentCategory::Organization, "calendar_check", source).with_raw(text).with_confidence(0.90);
        }

        // ── Communication ─────────────────────────────────────────────────────
        if lower.contains("send") || lower.contains("message") || lower.contains("email") || lower.contains("call") {
            return Intent::new(IntentCategory::Communication, "send_message", source).with_raw(text).with_confidence(0.85);
        }

        // ── USB ───────────────────────────────────────────────────────────────
        if matches_any(&lower, &["eject", "safely remove", "unmount"]) {
            return Intent::new(IntentCategory::System, "eject_usb", source).with_raw(text).with_confidence(0.92);
        }

        // ── Updates ───────────────────────────────────────────────────────────
        if matches_any(&lower, &["check for updates", "install updates", "update now", "apply updates"]) {
            return Intent::new(IntentCategory::System, "check_updates", source).with_raw(text).with_confidence(0.92);
        }
        if matches_any(&lower, &["switch channel", "change channel", "beta channel", "nightly channel"]) {
            return Intent::new(IntentCategory::System, "switch_channel", source).with_raw(text).with_confidence(0.90);
        }

        // ── Bundle manager ────────────────────────────────────────────────────
        if matches_any(&lower, &["install app", "install bundle", "add app"]) {
            return Intent::new(IntentCategory::System, "install_app", source).with_raw(text).with_confidence(0.90);
        }
        if matches_any(&lower, &["uninstall app", "remove app", "delete app"]) {
            return Intent::new(IntentCategory::System, "uninstall_app", source).with_raw(text).with_confidence(0.90);
        }

        // ── LLM model control ─────────────────────────────────────────────────
        if matches_any(&lower, &["load model", "switch model", "use model", "change model"]) {
            return Intent::new(IntentCategory::System, "load_model", source).with_raw(text).with_confidence(0.90);
        }
        if matches_any(&lower, &["unload model", "stop model", "turn off ai"]) {
            return Intent::new(IntentCategory::System, "unload_model", source).with_raw(text).with_confidence(0.90);
        }

        // ── Open app ──────────────────────────────────────────────────────────
        if lower.contains("open") || lower.contains("launch") || lower.contains("start") {
            let action = if lower.contains("terminal") || lower.contains("console") { "open_terminal" }
            else if lower.contains("file") || lower.contains("folder") { "open_files" }
            else if lower.contains("setting") || lower.contains("preference") { "open_settings" }
            else if lower.contains("browser") || lower.contains("web") || lower.contains("internet") { "open_browser" }
            else if lower.contains("calculator") { "open_calculator" }
            else if lower.contains("calendar") { "open_calendar" }
            else { "open_app" };
            return Intent::new(IntentCategory::System, action, source).with_raw(text).with_confidence(0.95);
        }

        // ── Information lookup ────────────────────────────────────────────────
        if lower.contains("what") || lower.contains("who") || lower.contains("when") || lower.contains("weather") || lower.contains("show me") {
            return Intent::new(IntentCategory::Information, "lookup", source).with_raw(text).with_confidence(0.75);
        }

        // ── Media ─────────────────────────────────────────────────────────────
        if lower.contains("play") || lower.contains("music") || lower.contains("video") || lower.contains("watch") {
            return Intent::new(IntentCategory::Entertainment, "play_media", source).with_raw(text).with_confidence(0.85);
        }

        // Default: unknown intent
        Intent::new(IntentCategory::Information, "unknown", source).with_raw(text).with_confidence(0.3)
    }
}

fn matches_any(text: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|p| text.contains(p))
}

fn extract_price(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    for (i, word) in words.iter().enumerate() {
        if word.starts_with('$') && word.len() > 1 { return Some(word.to_string()); }
        if word == &"under" || word == &"less" || word == &"below" {
            if let Some(next) = words.get(i + 1) {
                let cleaned = next.trim_start_matches('$').trim_end_matches(&[',', '.'][..]);
                if cleaned.parse::<f64>().is_ok() { return Some(format!("${}", cleaned)); }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_brightness() {
        let intent = IntentResolver::resolve("Make the screen brighter", IntentSource::Voice);
        assert_eq!(intent.action, "set_brightness");
        assert_eq!(intent.category, IntentCategory::System);
    }

    #[test]
    fn resolves_night_mode() {
        let intent = IntentResolver::resolve("Turn on night light", IntentSource::Voice);
        assert_eq!(intent.action, "set_night_mode");
    }

    #[test]
    fn resolves_wifi_connect() {
        let intent = IntentResolver::resolve("Connect to wifi HomeNetwork", IntentSource::Voice);
        assert_eq!(intent.action, "connect_wifi");
    }

    #[test]
    fn resolves_bluetooth_scan() {
        let intent = IntentResolver::resolve("Scan for bluetooth devices", IntentSource::Voice);
        assert_eq!(intent.action, "bluetooth_scan");
    }

    #[test]
    fn resolves_do_not_disturb() {
        let intent = IntentResolver::resolve("Enable do not disturb", IntentSource::Voice);
        assert_eq!(intent.action, "do_not_disturb");
    }

    #[test]
    fn resolves_lock_screen() {
        let intent = IntentResolver::resolve("Lock the screen", IntentSource::Voice);
        assert_eq!(intent.action, "lock_screen");
    }

    #[test]
    fn resolves_battery_query() {
        let intent = IntentResolver::resolve("How much battery do I have", IntentSource::Voice);
        assert_eq!(intent.action, "query_battery");
    }

    #[test]
    fn resolves_flight_booking() {
        let intent = IntentResolver::resolve("Book me a flight on Southwest under $800", IntentSource::Voice);
        assert_eq!(intent.category, IntentCategory::Commerce);
        assert!(intent.entities.iter().any(|e| e.value.contains("southwest")));
    }

    #[test]
    fn resolves_unknown_gracefully() {
        let intent = IntentResolver::resolve("xyzzy frobnicate the quux", IntentSource::Keyboard);
        assert_eq!(intent.category, IntentCategory::Information);
        assert!(intent.confidence < 0.5);
    }
}
