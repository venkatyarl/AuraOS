//! AuraOS User Manager daemon
//!
//! Manages user identities, authentication, and profile storage.
//! No passwords. Identity through presence.
//!
//! Bus subscriptions:
//!   biometric.auth_request  → authenticate using biometric data
//!   user.get_profile        → return profile for a user ID
//!   user.list_profiles      → return all enrolled users
//!   user.create_profile     → create a new user
//!   user.update_profile     → update an existing user
//!   user.delete_profile     → remove a user
//!
//! Bus publications:
//!   user.recognized         → when a user is authenticated
//!   user.auth_failed        → when authentication fails
//!   user.created            → when a new user is enrolled
//!   user.updated            → when a profile changes
//!   user.deleted            → when a user is removed

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use aura_user_manager::{
    profiles::{ProfileStore, ProfileError},
    switching::UserSwitcher,
    guest::GuestSession,
    UserProfile, UserId, UserRole, AuthMethod,
};
use std::collections::HashMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    println!("AuraOS User Manager starting...");

    // Initialize profile storage
    let store_path = std::env::var("AURA_USER_STORE")
        .unwrap_or_else(|_| "/var/lib/auraos/users".to_string());

    let store = ProfileStore::new(Path::new(&store_path))
        .or_else(|e| {
            log::warn!("Failed to create profile store at {}: {}. Using /tmp.", store_path, e);
            ProfileStore::new(Path::new("/tmp/auraos-users"))
        })
        .unwrap_or_else(|e| {
            log::error!("All profile store fallbacks failed: {e}. Running without persistence.");
            ProfileStore::new_unchecked(Path::new("/dev/null"))
        });

    // Create default owner if no users exist
    let users = store.list().unwrap_or_default();
    if users.is_empty() {
        println!("  No users found — creating default owner 'aura'");
        let owner = create_default_owner();
        if let Err(e) = store.save(&owner) {
            log::error!("Failed to save default owner: {}", e);
        }
    }

    let mut state = UserManagerState {
        store,
        switcher: UserSwitcher::new(),
        guests: HashMap::new(),
        active_user: None,
    };

    // Connect to bus
    let mut bus = OptionalBusClient::connect("aura-user-manager");
    bus.subscribe("biometric.auth_request");
    bus.subscribe("user.get_profile");
    bus.subscribe("user.list_profiles");
    bus.subscribe("user.create_profile");
    bus.subscribe("user.update_profile");
    bus.subscribe("user.delete_profile");
    bus.subscribe("user.switch_to");

    if bus.is_connected() {
        println!("  Bus: connected");
    } else {
        println!("  Bus: not available — running standalone");
    }

    println!("User manager ready. {} user(s) enrolled.", state.store.list().unwrap_or_default().len());

    loop {
        // Process bus events
        for msg in bus.drain() {
            match msg.op {
                BusOp::Event | BusOp::Req => {
                    let topic = msg.topic.as_deref().unwrap_or("unknown");
                    match topic {
                        "biometric.auth_request" => {
                            handle_auth_request(&mut state, &msg.payload, &mut bus);
                        }
                        "user.get_profile" => {
                            handle_get_profile(&mut state, &msg.payload, &mut bus);
                        }
                        "user.list_profiles" => {
                            handle_list_profiles(&mut state, &mut bus);
                        }
                        "user.create_profile" => {
                            handle_create_profile(&mut state, &msg.payload, &mut bus);
                        }
                        "user.update_profile" => {
                            handle_update_profile(&mut state, &msg.payload, &mut bus);
                        }
                        "user.delete_profile" => {
                            handle_delete_profile(&mut state, &msg.payload, &mut bus);
                        }
                        "user.switch_to" => {
                            handle_switch_to(&mut state, &msg.payload, &mut bus);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        // Clean up expired guest sessions
        state.guests.retain(|_id, guest| {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
            let expired = now > guest.expires_at;
            if expired {
                log::info!("[user-manager] Guest session {} expired", guest.session_id);
            }
            !expired
        });

        if aura_bus::signals::shutdown_requested() {
            log::info!("[user-manager] SIGTERM received — shutting down gracefully");
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

struct UserManagerState {
    store: ProfileStore,
    switcher: UserSwitcher,
    guests: HashMap<String, GuestSession>,
    active_user: Option<UserId>,
}

fn create_default_owner() -> UserProfile {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    UserProfile {
        id: UserId(1),
        name: "aura".to_string(),
        display_name: "Aura".to_string(),
        avatar: None,
        role: UserRole::Owner,
        biometrics: aura_user_manager::EnrolledBiometrics {
            face: false,
            face_angles: 0,
            voice: false,
            voice_phrases: 0,
            phone_paired: false,
            phone_name: None,
            typing_pattern: false,
            custom_gesture: false,
            pin_set: false,
            recovery_key: false,
        },
        preferences: aura_user_manager::UserPreferences {
            theme: "aura-dark".to_string(),
            language: "en".to_string(),
            timezone: "UTC".to_string(),
            companion_name: "Aura".to_string(),
            companion_voice: "default".to_string(),
            companion_personality: "casual".to_string(),
            dominant_hand: aura_user_manager::Hand::Right,
            text_size: aura_user_manager::TextSize::Medium,
            reduce_motion: false,
            high_contrast: false,
            notification_level: aura_user_manager::NotificationLevel::All,
        },
        created_at: now,
        last_active_at: now,
        login_count: 0,
    }
}

/// Handle biometric auth request — lookup user and publish result
fn handle_auth_request(state: &mut UserManagerState, payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    let Some(p) = payload else { return };

    let user_id = p.get("user_id").and_then(|v| v.as_str());
    let method = p.get("method").and_then(|v| v.as_str()).unwrap_or("unknown");
    let confidence = p.get("confidence").and_then(|v| v.as_f64()).unwrap_or(0.0);

    if confidence < 0.6 {
        log::debug!("[user-manager] Auth confidence too low: {:.0}%", confidence * 100.0);
        bus.publish("user.auth_failed", serde_json::json!({
            "reason": "low_confidence",
            "confidence": confidence,
        }));
        return;
    }

    // If user_id provided, try to load that specific user
    if let Some(uid_str) = user_id {
        if let Ok(id) = uid_str.parse::<u64>() {
            let user_id = UserId(id);
            match state.store.load(user_id) {
                Ok(profile) => {
                    log::info!("[user-manager] Authenticated '{}' via {} ({:.0}%)",
                        profile.display_name, method, confidence * 100.0);
                    bus.publish("user.recognized", serde_json::json!({
                        "user_id": uid_str,
                        "display_name": profile.display_name,
                        "method": method,
                        "confidence": confidence,
                    }));
                    state.active_user = Some(user_id);
                    return;
                }
                Err(ProfileError::NotFound(_)) => {
                    log::warn!("[user-manager] User {} not found", id);
                }
                Err(e) => {
                    log::warn!("[user-manager] Failed to load user {}: {}", id, e);
                }
            }
        }
    }

    // If no specific user matched, try to find by confidence-based matching
    // (In a real system, this would compare biometric templates)
    match state.store.list() {
        Ok(profiles) => {
            if let Some(profile) = profiles.first() {
                let uid = profile.id.0.to_string();
                log::info!("[user-manager] Best-match authenticated '{}' via {} ({:.0}%)",
                    profile.display_name, method, confidence * 100.0);
                bus.publish("user.recognized", serde_json::json!({
                    "user_id": uid,
                    "display_name": profile.display_name,
                    "method": method,
                    "confidence": confidence,
                }));
                state.active_user = Some(profile.id);
            } else {
                log::warn!("[user-manager] No users enrolled — cannot authenticate");
                bus.publish("user.auth_failed", serde_json::json!({
                    "reason": "no_users",
                }));
            }
        }
        Err(e) => {
            log::warn!("[user-manager] Failed to list users: {}", e);
            bus.publish("user.auth_failed", serde_json::json!({
                "reason": "store_error",
                "error": e.to_string(),
            }));
        }
    }
}

fn handle_get_profile(state: &mut UserManagerState, payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    let Some(p) = payload else { return };
    let user_id = p.get("user_id").and_then(|v| v.as_str());

    if let Some(uid_str) = user_id {
        if let Ok(id) = uid_str.parse::<u64>() {
            match state.store.load(UserId(id)) {
                Ok(profile) => {
                    bus.publish("user.profile", serde_json::json!({
                        "user_id": uid_str,
                        "name": profile.name,
                        "display_name": profile.display_name,
                        "role": format!("{:?}", profile.role),
                        "theme": profile.preferences.theme,
                        "language": profile.preferences.language,
                    }));
                }
                Err(ProfileError::NotFound(_)) => {
                    bus.publish("user.profile_not_found", serde_json::json!({"user_id": uid_str}));
                }
                Err(e) => {
                    log::warn!("[user-manager] get_profile error: {}", e);
                }
            }
        }
    }
}

fn handle_list_profiles(state: &mut UserManagerState, bus: &mut OptionalBusClient) {
    match state.store.list() {
        Ok(profiles) => {
            let list: Vec<serde_json::Value> = profiles.iter().map(|p| {
                serde_json::json!({
                    "user_id": p.id.0,
                    "name": p.name,
                    "display_name": p.display_name,
                    "role": format!("{:?}", p.role),
                    "last_active_at": p.last_active_at,
                })
            }).collect();
            bus.publish("user.profiles_list", serde_json::json!({"profiles": list}));
        }
        Err(e) => {
            log::warn!("[user-manager] list_profiles error: {}", e);
        }
    }
}

fn handle_create_profile(state: &mut UserManagerState, payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    let Some(p) = payload else { return };

    let name = p.get("name").and_then(|v| v.as_str()).unwrap_or("unnamed");
    let display_name = p.get("display_name").and_then(|v| v.as_str()).unwrap_or(name);
    let role_str = p.get("role").and_then(|v| v.as_str()).unwrap_or("adult");

    let role = match role_str {
        "owner" => UserRole::Owner,
        "child" => UserRole::Child,
        "guest" => UserRole::Guest,
        "managed" => UserRole::Managed,
        _ => UserRole::Adult,
    };

    let id = match state.store.next_id() {
        Ok(id) => id,
        Err(e) => {
            log::warn!("[user-manager] Failed to get next user ID: {}", e);
            return;
        }
    };

    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let profile = UserProfile {
        id,
        name: name.to_string(),
        display_name: display_name.to_string(),
        avatar: None,
        role,
        biometrics: aura_user_manager::EnrolledBiometrics {
            face: false, face_angles: 0,
            voice: false, voice_phrases: 0,
            phone_paired: false, phone_name: None,
            typing_pattern: false, custom_gesture: false,
            pin_set: false, recovery_key: false,
        },
        preferences: aura_user_manager::UserPreferences {
            theme: "aura-dark".to_string(),
            language: "en".to_string(),
            timezone: "UTC".to_string(),
            companion_name: "Aura".to_string(),
            companion_voice: "default".to_string(),
            companion_personality: "casual".to_string(),
            dominant_hand: aura_user_manager::Hand::Right,
            text_size: aura_user_manager::TextSize::Medium,
            reduce_motion: false,
            high_contrast: false,
            notification_level: aura_user_manager::NotificationLevel::All,
        },
        created_at: now,
        last_active_at: now,
        login_count: 0,
    };

    match state.store.save(&profile) {
        Ok(_) => {
            log::info!("[user-manager] Created user '{}' (id={})", display_name, id.0);
            bus.publish("user.created", serde_json::json!({
                "user_id": id.0,
                "name": name,
                "display_name": display_name,
                "role": role_str,
            }));
        }
        Err(e) => {
            log::warn!("[user-manager] Failed to create user: {}", e);
        }
    }
}

fn handle_update_profile(state: &mut UserManagerState, payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    let Some(p) = payload else { return };
    let user_id = p.get("user_id").and_then(|v| v.as_str());

    if let Some(uid_str) = user_id {
        if let Ok(id) = uid_str.parse::<u64>() {
            let user_id = UserId(id);
            match state.store.load(user_id) {
                Ok(mut profile) => {
                    if let Some(name) = p.get("name").and_then(|v| v.as_str()) {
                        profile.name = name.to_string();
                    }
                    if let Some(display_name) = p.get("display_name").and_then(|v| v.as_str()) {
                        profile.display_name = display_name.to_string();
                    }
                    if let Some(theme) = p.get("theme").and_then(|v| v.as_str()) {
                        profile.preferences.theme = theme.to_string();
                    }
                    if let Some(lang) = p.get("language").and_then(|v| v.as_str()) {
                        profile.preferences.language = lang.to_string();
                    }

                    match state.store.save(&profile) {
                        Ok(_) => {
                            log::info!("[user-manager] Updated user '{}'", profile.display_name);
                            bus.publish("user.updated", serde_json::json!({
                                "user_id": id,
                                "display_name": profile.display_name,
                            }));
                        }
                        Err(e) => {
                            log::warn!("[user-manager] Failed to update user: {}", e);
                        }
                    }
                }
                Err(e) => {
                    log::warn!("[user-manager] Update failed — user not found: {}", e);
                }
            }
        }
    }
}

fn handle_delete_profile(state: &mut UserManagerState, payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    let Some(p) = payload else { return };
    let user_id = p.get("user_id").and_then(|v| v.as_str());

    if let Some(uid_str) = user_id {
        if let Ok(id) = uid_str.parse::<u64>() {
            let user_id = UserId(id);
            match state.store.delete(user_id) {
                Ok(_) => {
                    log::info!("[user-manager] Deleted user {}", id);
                    bus.publish("user.deleted", serde_json::json!({"user_id": id}));
                    if state.active_user == Some(user_id) {
                        state.active_user = None;
                    }
                }
                Err(ProfileError::NotFound(_)) => {
                    log::warn!("[user-manager] Cannot delete — user {} not found", id);
                }
                Err(e) => {
                    log::warn!("[user-manager] Failed to delete user: {}", e);
                }
            }
        }
    }
}

fn handle_switch_to(state: &mut UserManagerState, payload: &Option<serde_json::Value>, bus: &mut OptionalBusClient) {
    let Some(p) = payload else { return };
    let user_id = p.get("user_id").and_then(|v| v.as_str());

    if let Some(uid_str) = user_id {
        if let Ok(id) = uid_str.parse::<u64>() {
            let user_id = UserId(id);
            match state.store.load(user_id) {
                Ok(profile) => {
                    let _now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
                    state.switcher.commit_switch(user_id, AuthMethod::Face);
                    state.active_user = Some(user_id);

                    log::info!("[user-manager] Switched to '{}'", profile.display_name);
                    bus.publish("user.switched", serde_json::json!({
                        "user_id": id,
                        "display_name": profile.display_name,
                        "from_user": state.active_user.map(|u| u.0),
                    }));
                }
                Err(_) => {
                    log::warn!("[user-manager] Cannot switch — user {} not found", id);
                }
            }
        }
    }
}
