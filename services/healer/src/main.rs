//! AuraOS Self-Healing Service — main
//!
//! Connects to the bus as "aura-healer", monitors all services,
//! detects anomalies, auto-remediates, and generates incident reports.

use aura_bus::client::OptionalBusClient;
use aura_bus::protocol::BusOp;
use aura_healer::{
    AnomalyDetector, AutoRemediator, HealthMonitor, RootCauseAnalyzer,
    generate_insights, now_secs, RemediationAction,
};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct HealerState {
    monitor: HealthMonitor,
    detector: AnomalyDetector,
    remediator: AutoRemediator,
    analyzer: RootCauseAnalyzer,
    incidents: Vec<aura_healer::IncidentReport>,
    incident_counter: u64,
}

fn main() {
    env_logger::init();
    aura_bus::signals::install_handler();

    println!("AuraOS Healer starting...");

    let state = Arc::new(Mutex::new(HealerState {
        monitor: HealthMonitor::new(),
        detector: AnomalyDetector::new(),
        remediator: AutoRemediator::new(),
        analyzer: RootCauseAnalyzer::new("/opt/auraos/services"),
        incidents: Vec::new(),
        incident_counter: 0,
    }));

    let mut bus = OptionalBusClient::connect("aura-healer");
    bus.subscribe("service.heartbeat");
    bus.subscribe("service.status");
    bus.subscribe("bus.error");
    bus.subscribe("caps.audit");

    bus.publish("healer.ready", serde_json::json!({ "service": "aura-healer" }));

    println!("Healer ready.");

    let mut tick: u64 = 0;
    loop {
        // Process bus messages
        for msg in bus.drain() {
            match msg.op {
                BusOp::Event | BusOp::Req => {
                    let topic = msg.topic.as_deref().unwrap_or("unknown");
                    let id = msg.id.as_deref().unwrap_or("");
                    let from = msg.from.as_deref().unwrap_or("unknown");
                    match topic {
                        "service.heartbeat" => {
                            let mut s = state.lock().unwrap();
                            let payload = msg.payload.unwrap_or(serde_json::Value::Null);
                            s.monitor.record_heartbeat(from, &payload);
                            s.monitor.record_bus_message(from);
                        }
                        "service.status" => {
                            let mut s = state.lock().unwrap();
                            let payload = msg.payload.unwrap_or(serde_json::Value::Null);
                            let name = payload
                                .get("name")
                                .and_then(|v| v.as_str())
                                .unwrap_or(from);
                            s.monitor.record_status(name, &payload);
                        }
                        "bus.error" => {
                            let mut s = state.lock().unwrap();
                            if let Some(ref payload) = msg.payload {
                                if let Some(service) = payload.get("service").and_then(|v| v.as_str()) {
                                    if let Some(health) = s.monitor.get_health_mut(service) {
                                        health.last_error = Some(
                                            payload
                                                .get("error")
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("bus error")
                                                .to_string(),
                                        );
                                    }
                                }
                            }
                        }
                        "caps.audit" => {
                            // Tracked for correlation; no immediate action needed.
                        }
                        "healer.health" => {
                            let s = state.lock().unwrap();
                            let all: Vec<_> = s.monitor.get_all_health().into_iter().cloned().collect();
                            bus.reply_ok(id, serde_json::json!({ "services": all }));
                        }
                        "healer.health.service" => {
                            let s = state.lock().unwrap();
                            let name = msg
                                .payload
                                .as_ref()
                                .and_then(|p| p.get("service"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            let health = s.monitor.get_health(name).cloned();
                            if let Some(h) = health {
                                bus.reply_ok(id, serde_json::json!({ "service": h }));
                            } else {
                                bus.reply_err(id, format!("Service '{}' not found", name));
                            }
                        }
                        "healer.incidents" => {
                            let s = state.lock().unwrap();
                            let limit = msg
                                .payload
                                .as_ref()
                                .and_then(|p| p.get("limit"))
                                .and_then(|v| v.as_u64())
                                .unwrap_or(10) as usize;
                            let recent: Vec<_> = s.incidents.iter().rev().take(limit).cloned().collect();
                            bus.reply_ok(id, serde_json::json!({ "incidents": recent }));
                        }
                        "healer.remediate" => {
                            let mut s = state.lock().unwrap();
                            if let Some(ref p) = msg.payload {
                                let action = RemediationAction {
                                    action_type: p
                                        .get("action_type")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("restart")
                                        .to_string(),
                                    target: p
                                        .get("target")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string(),
                                    reason: p
                                        .get("reason")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("manual")
                                        .to_string(),
                                    backoff_secs: p
                                        .get("backoff_secs")
                                        .and_then(|v| v.as_u64())
                                        .unwrap_or(30),
                                };
                                if action.target.is_empty() {
                                    bus.reply_err(id, "missing target");
                                } else if let Some(result) = s.remediator.manual_remediate(&action) {
                                    bus.reply_ok(id, serde_json::json!({ "result": result }));
                                } else {
                                    bus.reply_err(id, "remediation blocked by backoff");
                                }
                            } else {
                                bus.reply_err(id, "missing payload");
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        tick += 1;

        // Every 2 seconds: health monitoring and anomaly detection
        if tick % 2 == 0 {
            let mut s = state.lock().unwrap();
            s.monitor.update_health_states();
            let anomalies = {
                let HealerState { detector, monitor, .. } = &mut *s;
                detector.detect(monitor)
            };

            for anomaly in anomalies {
                bus.publish(
                    "healer.anomaly_detected",
                    serde_json::to_value(&anomaly).unwrap_or(serde_json::Value::Null),
                );

                let should_remediate = match anomaly.severity.as_str() {
                    "critical" => true,
                    "warning" => matches!(
                        anomaly.anomaly_type.as_str(),
                        "no_heartbeat" | "memory_leak"
                    ),
                    _ => false,
                };

                if should_remediate {
                    bus.publish(
                        "healer.remediation_attempted",
                        serde_json::to_value(&anomaly).unwrap_or(serde_json::Value::Null),
                    );
                    if let Some(result) = s.remediator.remediate(&anomaly) {
                        bus.publish(
                            "healer.remediation_result",
                            serde_json::to_value(&result).unwrap_or(serde_json::Value::Null),
                        );
                    }
                }
            }
        }

        // Every 5 seconds: healer heartbeat
        if tick % 5 == 0 {
            bus.publish(
                "healer.heartbeat",
                serde_json::json!({
                    "ts": now_secs(),
                    "status": "ok",
                }),
            );
        }

        // Every 60 seconds: deep analysis (root cause, predictive insights)
        if tick % 60 == 0 {
            let mut s = state.lock().unwrap();
            s.analyzer.refresh();
            let incident_id = format!("INC-{}", s.incident_counter);
            s.incident_counter += 1;

            let report = s.analyzer.generate_incident_report(
                &incident_id,
                &s.monitor,
                s.remediator.history_map(),
            );
            if !report.affected_services.is_empty() {
                bus.publish(
                    "healer.incident_report",
                    serde_json::to_value(&report).unwrap_or(serde_json::Value::Null),
                );
                s.incidents.push(report);
            }

            let insights = generate_insights(&s.monitor);
            for insight in insights {
                bus.publish(
                    "healer.insight",
                    serde_json::to_value(&insight).unwrap_or(serde_json::Value::Null),
                );
            }
        }

        if aura_bus::signals::shutdown_requested() {
            log::info!("[healer] SIGTERM received — shutting down gracefully");
            break;
        }

        std::thread::sleep(Duration::from_secs(1));
    }
}
