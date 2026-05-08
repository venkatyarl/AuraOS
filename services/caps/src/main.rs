//! AuraOS Capability Security Service
//!
//! Connects as "aura-caps" on the bus.
//! Handles capability grants, checks, revocations, and audit queries.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use aura_caps::{
    AuditAction, AuditEntry, AuditLog, AuditResult, Capability, CapabilityRegistry, CapabilityToken,
    Decision, PermissionEnforcer, cap_desc, make_token_id, now_secs,
};
use std::time::Duration;

struct CapsState {
    registry: CapabilityRegistry,
    audit: AuditLog,
    pending: Vec<PendingApproval>,
}

struct PendingApproval {
    id: String,
    service: String,
    capability: Capability,
    requested_at: u64,
}

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    println!("AuraOS Capability Service starting...");

    let mut state = CapsState {
        registry: CapabilityRegistry::new(),
        audit: AuditLog::new(),
        pending: Vec::new(),
    };

    let mut bus = OptionalBusClient::connect("aura-caps");
    bus.subscribe("caps.request");
    bus.subscribe("caps.approve");
    bus.subscribe("caps.deny");
    bus.subscribe("caps.revoke");

    bus.publish("caps.ready", serde_json::json!({ "service": "aura-caps" }));

    println!("Capability service ready.");

    let mut tick: u64 = 0;
    loop {
        for msg in bus.drain() {
            match msg.op {
                BusOp::Event | BusOp::Req => {
                    let topic = msg.topic.as_deref().unwrap_or("unknown");
                    let id = msg.id.as_deref().unwrap_or("");
                    match topic {
                        "caps.request" => handle_request(&mut state, &msg.payload, &mut bus),
                        "caps.approve" => handle_approve(&mut state, &msg.payload, &mut bus),
                        "caps.deny" => handle_deny(&mut state, &msg.payload, &mut bus),
                        "caps.revoke" => handle_revoke(&mut state, &msg.payload, &mut bus),
                        "caps.check" => handle_check(&mut state, &msg.payload, id, &mut bus),
                        "caps.list" => handle_list(&mut state, &msg.payload, id, &mut bus),
                        "caps.audit" => handle_audit(&mut state, &msg.payload, id, &mut bus),
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        tick += 1;

        // Every 10s: expire old capabilities
        if tick % 10 == 0 {
            let now = now_secs();
            let expired = state.registry.cleanup_expired(now);
            for (service, token) in expired {
                state.audit.log(AuditEntry {
                    timestamp: now,
                    action: AuditAction::Expire,
                    service,
                    capability: cap_desc(&token.capability),
                    result: AuditResult::Success,
                    reason: Some("auto-expired".to_string()),
                });
                bus.publish("caps.revoked", serde_json::json!({
                    "service": token.service,
                    "token_id": token.id,
                    "capability": token.capability,
                    "reason": "expired",
                }));
            }
        }

        // Every 30s: status heartbeat
        if tick % 30 == 0 {
            let active = state.registry.total_grants();
            let pending_count = state.pending.len();
            let recent_denials = state
                .audit
                .recent(20)
                .into_iter()
                .filter(|e| matches!(e.action, AuditAction::Deny))
                .count();
            bus.publish("caps.status", serde_json::json!({
                "active_grants": active,
                "pending_approvals": pending_count,
                "recent_denials": recent_denials,
            }));
        }

        // Drop stale pending approvals (> 5 min)
        let now = now_secs();
        state.pending.retain(|p| now.saturating_sub(p.requested_at) < 300);

        if aura_bus::signals::shutdown_requested() {
            log::info!("[caps] SIGTERM received — shutting down gracefully");
            break;
        }

        std::thread::sleep(Duration::from_secs(1));
    }
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

fn handle_request(
    state: &mut CapsState,
    payload: &Option<serde_json::Value>,
    bus: &mut OptionalBusClient,
) {
    let Some(p) = payload else { return };
    let service = p.get("service").and_then(|v| v.as_str()).unwrap_or("");
    if service.is_empty() {
        return;
    }

    let cap: Capability = match p.get("capability").cloned().unwrap_or(serde_json::Value::Null) {
        val => match serde_json::from_value(val) {
            Ok(c) => c,
            Err(e) => {
                log::warn!("[caps] Invalid capability in request: {e}");
                return;
            }
        },
    };

    // Already granted?
    if PermissionEnforcer::check(service, &cap, &state.registry) {
        bus.publish("caps.granted", serde_json::json!({
            "service": service,
            "capability": cap,
            "reason": "already_granted",
        }));
        return;
    }

    match PermissionEnforcer::evaluate_request(service, &cap) {
        Decision::AutoGrant => {
            let token = CapabilityToken {
                id: make_token_id(service, &cap),
                service: service.to_string(),
                capability: cap.clone(),
                granted_at: now_secs(),
                expires_at: None,
                granted_by: "system".to_string(),
                signature: None,
            };
            state.registry.add_grant(token.clone());
            state.audit.log(AuditEntry {
                timestamp: now_secs(),
                action: AuditAction::Grant,
                service: service.to_string(),
                capability: cap_desc(&cap),
                result: AuditResult::Success,
                reason: Some("auto_granted".to_string()),
            });
            bus.publish("caps.granted", serde_json::json!({
                "service": service,
                "capability": cap,
                "token_id": token.id,
            }));
        }
        Decision::NeedsApproval { reason } => {
            let req_id = format!("req-{}-{}", service, now_secs());
            state.pending.push(PendingApproval {
                id: req_id.clone(),
                service: service.to_string(),
                capability: cap.clone(),
                requested_at: now_secs(),
            });
            state.audit.log(AuditEntry {
                timestamp: now_secs(),
                action: AuditAction::Grant,
                service: service.to_string(),
                capability: cap_desc(&cap),
                result: AuditResult::Pending,
                reason: Some(reason.clone()),
            });
            bus.publish("caps.approval_needed", serde_json::json!({
                "request_id": req_id,
                "service": service,
                "capability": cap,
                "reason": reason,
            }));
        }
        Decision::Deny { reason } => {
            state.audit.log(AuditEntry {
                timestamp: now_secs(),
                action: AuditAction::Deny,
                service: service.to_string(),
                capability: cap_desc(&cap),
                result: AuditResult::Failure,
                reason: Some(reason.clone()),
            });
            bus.publish("caps.denied", serde_json::json!({
                "service": service,
                "capability": cap,
                "reason": reason,
            }));
        }
    }
}

fn handle_approve(
    state: &mut CapsState,
    payload: &Option<serde_json::Value>,
    bus: &mut OptionalBusClient,
) {
    let Some(p) = payload else { return };
    let req_id = p.get("request_id").and_then(|v| v.as_str()).unwrap_or("");
    if req_id.is_empty() {
        return;
    }

    let pos = state.pending.iter().position(|r| r.id == req_id);
    if let Some(idx) = pos {
        let pending = state.pending.remove(idx);
        let duration_mins = p.get("duration_mins").and_then(|v| v.as_u64());
        let expires_at = duration_mins.map(|m| now_secs() + m * 60);
        let granted_by = p.get("granted_by").and_then(|v| v.as_str()).unwrap_or("user");

        let token = CapabilityToken {
            id: make_token_id(&pending.service, &pending.capability),
            service: pending.service.clone(),
            capability: pending.capability.clone(),
            granted_at: now_secs(),
            expires_at,
            granted_by: granted_by.to_string(),
            signature: None,
        };
        state.registry.add_grant(token.clone());
        state.audit.log(AuditEntry {
            timestamp: now_secs(),
            action: AuditAction::Grant,
            service: pending.service.clone(),
            capability: cap_desc(&pending.capability),
            result: AuditResult::Success,
            reason: Some(format!("approved_by_{granted_by}")),
        });
        bus.publish("caps.granted", serde_json::json!({
            "service": pending.service,
            "capability": pending.capability,
            "token_id": token.id,
            "expires_at": expires_at,
        }));
    } else {
        log::warn!("[caps] Approve for unknown request_id: {req_id}");
    }
}

fn handle_deny(
    state: &mut CapsState,
    payload: &Option<serde_json::Value>,
    bus: &mut OptionalBusClient,
) {
    let Some(p) = payload else { return };
    let req_id = p.get("request_id").and_then(|v| v.as_str()).unwrap_or("");
    if let Some(idx) = state.pending.iter().position(|r| r.id == req_id) {
        let pending = state.pending.remove(idx);
        state.audit.log(AuditEntry {
            timestamp: now_secs(),
            action: AuditAction::Deny,
            service: pending.service.clone(),
            capability: cap_desc(&pending.capability),
            result: AuditResult::Failure,
            reason: Some("user_denied".to_string()),
        });
        bus.publish("caps.denied", serde_json::json!({
            "service": pending.service,
            "capability": pending.capability,
            "reason": "user_denied",
        }));
    }
}

fn handle_revoke(
    state: &mut CapsState,
    payload: &Option<serde_json::Value>,
    bus: &mut OptionalBusClient,
) {
    let Some(p) = payload else { return };
    let service = p.get("service").and_then(|v| v.as_str()).unwrap_or("");
    if service.is_empty() {
        return;
    }

    let token_id = p.get("token_id").and_then(|v| v.as_str());
    let cap = p.get("capability").and_then(|v| serde_json::from_value(v.clone()).ok());

    let mut revoked = false;
    if let Some(tid) = token_id {
        revoked = state.registry.revoke_by_id(service, tid);
        if revoked {
            state.audit.log(AuditEntry {
                timestamp: now_secs(),
                action: AuditAction::Revoke,
                service: service.to_string(),
                capability: tid.to_string(),
                result: AuditResult::Success,
                reason: Some("explicit_revoke".to_string()),
            });
            bus.publish("caps.revoked", serde_json::json!({
                "service": service,
                "token_id": tid,
                "reason": "revoked",
            }));
        }
    } else if let Some(ref c) = cap {
        let desc = cap_desc(c);
        revoked = state.registry.revoke_capability(service, c);
        if revoked {
            state.audit.log(AuditEntry {
                timestamp: now_secs(),
                action: AuditAction::Revoke,
                service: service.to_string(),
                capability: desc,
                result: AuditResult::Success,
                reason: Some("explicit_revoke".to_string()),
            });
            bus.publish("caps.revoked", serde_json::json!({
                "service": service,
                "capability": c,
                "reason": "revoked",
            }));
        }
    }

    if !revoked {
        log::debug!("[caps] Revoke did not match any grant for {service}");
    }
}

fn handle_check(
    state: &mut CapsState,
    payload: &Option<serde_json::Value>,
    id: &str,
    bus: &mut OptionalBusClient,
) {
    let Some(p) = payload else {
        bus.reply_err(id, "missing payload");
        return;
    };
    let service = p.get("service").and_then(|v| v.as_str()).unwrap_or("");
    let cap: Capability = match p.get("capability").cloned().unwrap_or(serde_json::Value::Null) {
        val => match serde_json::from_value(val) {
            Ok(c) => c,
            Err(e) => {
                bus.reply_err(id, format!("invalid capability: {e}"));
                return;
            }
        },
    };

    let allowed = PermissionEnforcer::check(service, &cap, &state.registry);
    state.audit.log(AuditEntry {
        timestamp: now_secs(),
        action: AuditAction::Use,
        service: service.to_string(),
        capability: cap_desc(&cap),
        result: if allowed {
            AuditResult::Success
        } else {
            AuditResult::Failure
        },
        reason: None,
    });
    bus.reply_ok(id, serde_json::json!({ "allowed": allowed }));
}

fn handle_list(
    state: &mut CapsState,
    payload: &Option<serde_json::Value>,
    id: &str,
    bus: &mut OptionalBusClient,
) {
    let service = payload
        .as_ref()
        .and_then(|p| p.get("service"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let caps = state.registry.grants_for(service);
    let list: Vec<serde_json::Value> = caps
        .iter()
        .map(|t| serde_json::to_value(t).unwrap_or(serde_json::Value::Null))
        .collect();
    bus.reply_ok(
        id,
        serde_json::json!({ "service": service, "capabilities": list }),
    );
}

fn handle_audit(
    state: &mut CapsState,
    payload: &Option<serde_json::Value>,
    id: &str,
    bus: &mut OptionalBusClient,
) {
    let limit = payload
        .as_ref()
        .and_then(|p| p.get("limit"))
        .and_then(|v| v.as_u64())
        .unwrap_or(50) as usize;
    let entries = state.audit.recent(limit);
    bus.reply_ok(id, serde_json::json!({ "entries": entries }));
}
