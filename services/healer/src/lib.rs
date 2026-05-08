//! AuraOS Self-Healing Service — library
//!
//! Health monitoring, anomaly detection, auto-remediation, root cause analysis.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::SystemTime;

// ---------------------------------------------------------------------------
// Data structures
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HealthState {
    Healthy,
    Warning,
    Critical,
    Dead,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceHealth {
    pub name: String,
    pub state: HealthState,
    pub last_heartbeat: u64,
    pub restart_count: u32,
    pub uptime_secs: u64,
    pub memory_mb: Option<u64>,
    pub cpu_percent: Option<f32>,
    pub bus_messages_per_min: u32,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    pub severity: String,
    pub service: String,
    pub anomaly_type: String,
    pub description: String,
    pub suggested_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationAction {
    pub action_type: String,
    pub target: String,
    pub reason: String,
    pub backoff_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemediationResult {
    pub action: RemediationAction,
    pub success: bool,
    pub message: String,
    pub ts: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentEvent {
    pub ts: u64,
    pub event: String,
    pub service: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentReport {
    pub incident_id: String,
    pub started_at: u64,
    pub resolved_at: Option<u64>,
    pub root_cause: String,
    pub affected_services: Vec<String>,
    pub timeline: Vec<IncidentEvent>,
    pub remediation_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthInsight {
    pub severity: String,
    pub category: String,
    pub message: String,
    pub ts: u64,
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn find_service_pid(name: &str) -> Option<u32> {
    let output = std::process::Command::new("pgrep")
        .args(["-f", &format!("^/opt/auraos/bin/{}", name)])
        .output()
        .ok()?;
    if output.status.success() {
        let line = String::from_utf8_lossy(&output.stdout);
        let first = line.lines().next()?.trim();
        if let Ok(pid) = first.parse::<u32>() {
            return Some(pid);
        }
    }
    // Fallback: read init state file
    if let Ok(text) = std::fs::read_to_string("/run/auraos/init-state.json") {
        if let Ok(json) = serde_json::from_str::<Value>(&text) {
            if let Some(services) = json.get("services").and_then(|v| v.as_array()) {
                for svc in services {
                    if svc.get("name").and_then(|v| v.as_str()) == Some(name) {
                        if let Some(pid) = svc.get("pid").and_then(|v| v.as_u64()) {
                            return Some(pid as u32);
                        }
                    }
                }
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
pub fn read_proc_stats(pid: u32) -> Result<(u64, Option<f32>), String> {
    let status_path = format!("/proc/{}/status", pid);
    let status = std::fs::read_to_string(&status_path).map_err(|e| e.to_string())?;
    let mut mem_kb = 0u64;
    for line in status.lines() {
        if line.starts_with("VmRSS:") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                mem_kb = parts[1].parse().unwrap_or(0);
            }
            break;
        }
    }
    let mem_mb = mem_kb / 1024;

    let stat_path = format!("/proc/{}/stat", pid);
    let stat = std::fs::read_to_string(&stat_path).map_err(|e| e.to_string())?;
    let fields: Vec<&str> = stat.split_whitespace().collect();
    if fields.len() > 15 {
        let _utime: u64 = fields[13].parse().unwrap_or(0);
        let _stime: u64 = fields[14].parse().unwrap_or(0);
        // CPU percentage requires a time-delta; returning None avoids misleading values.
        Ok((mem_mb, None))
    } else {
        Ok((mem_mb, None))
    }
}

#[cfg(not(target_os = "linux"))]
pub fn read_proc_stats(_pid: u32) -> Result<(u64, Option<f32>), String> {
    Err("Not implemented on non-Linux".to_string())
}

pub fn send_initctl_command(cmd: &str) -> Result<String, String> {
    let mut stream = UnixStream::connect("/run/auraos/initctl.sock")
        .map_err(|e| format!("Cannot connect to init: {}", e))?;
    stream.write_all(cmd.as_bytes()).map_err(|e| e.to_string())?;
    stream.shutdown(std::net::Shutdown::Write).ok();
    let mut resp = String::new();
    stream.read_to_string(&mut resp).ok();
    Ok(resp)
}

#[cfg(target_os = "linux")]
pub fn read_disk_usage(_path: &str) -> Result<f64, String> {
    let output = std::process::Command::new("df")
        .args(["-h", "/"])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("df failed".to_string());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 5 {
            let pct = parts[4].trim_end_matches('%').parse::<f64>().unwrap_or(0.0);
            return Ok(pct);
        }
    }
    Err("Could not parse df output".to_string())
}

#[cfg(not(target_os = "linux"))]
pub fn read_disk_usage(_path: &str) -> Result<f64, String> {
    Err("Not implemented on non-Linux".to_string())
}

#[cfg(target_os = "linux")]
pub fn read_memory_info() -> Result<(u64, u64), String> {
    let text = std::fs::read_to_string("/proc/meminfo").map_err(|e| e.to_string())?;
    let mut total = 0u64;
    let mut available = 0u64;
    for line in text.lines() {
        if line.starts_with("MemTotal:") {
            total = line.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        } else if line.starts_with("MemAvailable:") {
            available = line.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        }
    }
    let total_mb = total / 1024;
    let free_mb = available / 1024;
    Ok((total_mb, free_mb))
}

#[cfg(not(target_os = "linux"))]
pub fn read_memory_info() -> Result<(u64, u64), String> {
    Err("Not implemented on non-Linux".to_string())
}

#[cfg(target_os = "linux")]
pub fn read_load_average() -> Result<f64, String> {
    let text = std::fs::read_to_string("/proc/loadavg").map_err(|e| e.to_string())?;
    let first = text.split_whitespace().next().unwrap_or("0");
    first.parse().map_err(|e: std::num::ParseFloatError| e.to_string())
}

#[cfg(not(target_os = "linux"))]
pub fn read_load_average() -> Result<f64, String> {
    Err("Not implemented on non-Linux".to_string())
}

// ---------------------------------------------------------------------------
// HealthMonitor
// ---------------------------------------------------------------------------

pub struct HealthMonitor {
    services: HashMap<String, ServiceHealth>,
    message_counts: HashMap<String, Vec<(u64, u32)>>,
    memory_history: HashMap<String, Vec<(u64, u64)>>,
    restart_log: HashMap<String, Vec<u64>>,
    last_health_update: u64,
}

impl HealthMonitor {
    pub fn new() -> Self {
        Self {
            services: HashMap::new(),
            message_counts: HashMap::new(),
            memory_history: HashMap::new(),
            restart_log: HashMap::new(),
            last_health_update: 0,
        }
    }

    pub fn record_heartbeat(&mut self, name: &str, payload: &Value) {
        let now = now_secs();
        let mut health = self.services.get(name).cloned().unwrap_or_else(|| ServiceHealth {
            name: name.to_string(),
            state: HealthState::Unknown,
            last_heartbeat: 0,
            restart_count: 0,
            uptime_secs: 0,
            memory_mb: None,
            cpu_percent: None,
            bus_messages_per_min: 0,
            last_error: None,
        });

        health.last_heartbeat = now;
        if let Some(uptime) = payload.get("uptime_secs").and_then(|v| v.as_u64()) {
            health.uptime_secs = uptime;
        }
        if let Some(restarts) = payload.get("restart_count").and_then(|v| v.as_u64()) {
            health.restart_count = restarts as u32;
        }
        if let Some(mem) = payload.get("memory_mb").and_then(|v| v.as_u64()) {
            health.memory_mb = Some(mem);
            self.memory_history.entry(name.to_string()).or_default().push((now, mem));
        }
        if let Some(cpu) = payload.get("cpu_percent").and_then(|v| v.as_f64()) {
            health.cpu_percent = Some(cpu as f32);
        }
        if let Some(err) = payload.get("last_error").and_then(|v| v.as_str()) {
            health.last_error = Some(err.to_string());
        }
        if let Some(msgs) = payload.get("bus_messages_per_min").and_then(|v| v.as_u64()) {
            health.bus_messages_per_min = msgs as u32;
            self.message_counts.entry(name.to_string()).or_default().push((now, msgs as u32));
        }

        // Trim old history (keep last 30 min)
        if let Some(hist) = self.message_counts.get_mut(name) {
            hist.retain(|(t, _)| now.saturating_sub(*t) < 1800);
        }
        if let Some(hist) = self.memory_history.get_mut(name) {
            hist.retain(|(t, _)| now.saturating_sub(*t) < 1800);
        }

        self.services.insert(name.to_string(), health);
    }

    pub fn record_status(&mut self, name: &str, payload: &Value) {
        self.record_heartbeat(name, payload);
    }

    pub fn record_bus_message(&mut self, from: &str) {
        let now = now_secs();
        let hist = self.message_counts.entry(from.to_string()).or_default();
        if let Some(last) = hist.last_mut() {
            if now / 60 == last.0 / 60 {
                last.1 += 1;
            } else {
                hist.push((now, 1));
            }
        } else {
            hist.push((now, 1));
        }
    }

    pub fn update_health_states(&mut self) {
        let now = now_secs();
        self.last_health_update = now;

        let names: Vec<String> = self.services.keys().cloned().collect();
        for name in names {
            let msgs_per_min = self.current_message_rate(&name);
            let Some(health) = self.services.get_mut(&name) else {
                continue;
            };
            let elapsed = now.saturating_sub(health.last_heartbeat);
            health.bus_messages_per_min = msgs_per_min;

            if let Some(pid) = find_service_pid(&name) {
                if let Ok((mem, cpu)) = read_proc_stats(pid) {
                    health.memory_mb = Some(mem);
                    health.cpu_percent = cpu;
                    self.memory_history.entry(name.clone()).or_default().push((now, mem));
                }
            }

            if health.state == HealthState::Dead {
                continue;
            }

            health.state = if elapsed > 30 {
                HealthState::Critical
            } else if elapsed > 15 {
                HealthState::Warning
            } else if health.restart_count > 5 {
                HealthState::Warning
            } else if health.memory_mb.map_or(false, |m| m > 512) {
                HealthState::Warning
            } else if health.cpu_percent.map_or(false, |c| c > 80.0) {
                HealthState::Warning
            } else {
                HealthState::Healthy
            };
        }
    }

    fn current_message_rate(&self, name: &str) -> u32 {
        let now = now_secs();
        self.message_counts
            .get(name)
            .map(|hist| hist.iter().filter(|(t, _)| now.saturating_sub(*t) < 60).map(|(_, c)| c).sum())
            .unwrap_or(0)
    }

    pub fn get_health(&self, name: &str) -> Option<&ServiceHealth> {
        self.services.get(name)
    }

    pub fn get_health_mut(&mut self, name: &str) -> Option<&mut ServiceHealth> {
        self.services.get_mut(name)
    }

    pub fn get_all_health(&self) -> Vec<&ServiceHealth> {
        self.services.values().collect()
    }

    pub fn get_health_map(&self) -> &HashMap<String, ServiceHealth> {
        &self.services
    }

    pub fn record_restart(&mut self, name: &str) {
        let now = now_secs();
        self.restart_log.entry(name.to_string()).or_default().push(now);
        if let Some(health) = self.services.get_mut(name) {
            health.restart_count += 1;
        }
    }

    pub fn get_memory_history(&self, name: &str) -> Vec<(u64, u64)> {
        self.memory_history.get(name).cloned().unwrap_or_default()
    }

    pub fn get_message_history(&self, name: &str) -> Vec<(u64, u32)> {
        self.message_counts.get(name).cloned().unwrap_or_default()
    }

    pub fn get_restarts_in_window(&self, name: &str, window_secs: u64) -> u32 {
        let now = now_secs();
        self.restart_log.get(name).map(|log| {
            log.iter().filter(|t| now.saturating_sub(**t) < window_secs).count() as u32
        }).unwrap_or(0)
    }
}

impl Default for HealthMonitor {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// AnomalyDetector
// ---------------------------------------------------------------------------

pub struct Baseline {
    pub avg_messages_per_min: f64,
    pub avg_memory_mb: f64,
    pub avg_restarts_per_10min: f64,
    pub samples: u32,
}

pub struct AnomalyDetector {
    baselines: HashMap<String, Baseline>,
}

impl AnomalyDetector {
    pub fn new() -> Self {
        Self { baselines: HashMap::new() }
    }

    pub fn update_baseline(&mut self, name: &str, monitor: &HealthMonitor) {
        let msg_hist = monitor.get_message_history(name);
        let mem_hist = monitor.get_memory_history(name);
        let restarts = monitor.get_restarts_in_window(name, 600);

        if msg_hist.len() < 3 {
            return;
        }

        let avg_msgs = msg_hist.iter().map(|(_, c)| *c as f64).sum::<f64>() / msg_hist.len() as f64;
        let avg_mem = mem_hist.iter().map(|(_, m)| *m as f64).sum::<f64>() / mem_hist.len().max(1) as f64;

        let baseline = Baseline {
            avg_messages_per_min: avg_msgs,
            avg_memory_mb: avg_mem,
            avg_restarts_per_10min: restarts as f64,
            samples: msg_hist.len() as u32,
        };
        self.baselines.insert(name.to_string(), baseline);
    }

    pub fn detect(&mut self, monitor: &HealthMonitor) -> Vec<Anomaly> {
        let mut anomalies = Vec::new();
        let now = now_secs();

        for (name, health) in monitor.get_health_map() {
            self.update_baseline(name, monitor);
            let baseline = self.baselines.get(name);
            let elapsed = now.saturating_sub(health.last_heartbeat);

            if elapsed > 30 {
                anomalies.push(Anomaly {
                    severity: "critical".to_string(),
                    service: name.clone(),
                    anomaly_type: "no_heartbeat".to_string(),
                    description: format!("No heartbeat from {} for {}s", name, elapsed),
                    suggested_action: "restart".to_string(),
                });
            } else if elapsed > 15 {
                anomalies.push(Anomaly {
                    severity: "warning".to_string(),
                    service: name.clone(),
                    anomaly_type: "no_heartbeat".to_string(),
                    description: format!("Late heartbeat from {} ({}s)", name, elapsed),
                    suggested_action: "monitor".to_string(),
                });
            }

            if let Some(base) = baseline {
                if health.bus_messages_per_min == 0 && base.avg_messages_per_min > 1.0 {
                    anomalies.push(Anomaly {
                        severity: "warning".to_string(),
                        service: name.clone(),
                        anomaly_type: "message_drop".to_string(),
                        description: format!(
                            "Message rate dropped to 0 for {} (baseline {:.1}/min)",
                            name, base.avg_messages_per_min
                        ),
                        suggested_action: "restart".to_string(),
                    });
                }
                if health.bus_messages_per_min as f64 > base.avg_messages_per_min * 10.0
                    && base.avg_messages_per_min > 0.0
                {
                    anomalies.push(Anomaly {
                        severity: "warning".to_string(),
                        service: name.clone(),
                        anomaly_type: "message_spike".to_string(),
                        description: format!(
                            "Message rate spike on {}: {}/min (baseline {:.1}/min)",
                            name, health.bus_messages_per_min, base.avg_messages_per_min
                        ),
                        suggested_action: "throttle".to_string(),
                    });
                }
            }

            let mem_hist = monitor.get_memory_history(name);
            if mem_hist.len() >= 5 {
                let first = mem_hist[0].1;
                let last = mem_hist[mem_hist.len() - 1].1;
                let growth = last.saturating_sub(first);
                if growth > 100 && last > first {
                    anomalies.push(Anomaly {
                        severity: "warning".to_string(),
                        service: name.clone(),
                        anomaly_type: "memory_leak".to_string(),
                        description: format!(
                            "Memory grew from {}MB to {}MB over {} samples",
                            first, last, mem_hist.len()
                        ),
                        suggested_action: "restart".to_string(),
                    });
                }
            }

            let restarts_10min = monitor.get_restarts_in_window(name, 600);
            if restarts_10min > 5 {
                anomalies.push(Anomaly {
                    severity: "critical".to_string(),
                    service: name.clone(),
                    anomaly_type: "high_restart".to_string(),
                    description: format!("{} restarted {} times in 10 minutes", name, restarts_10min),
                    suggested_action: "escalate".to_string(),
                });
            }
        }

        let critical_count = monitor
            .get_all_health()
            .iter()
            .filter(|h| h.state == HealthState::Critical)
            .count();
        let dead_count = monitor
            .get_all_health()
            .iter()
            .filter(|h| h.state == HealthState::Dead)
            .count();
        if critical_count + dead_count >= 3 {
            anomalies.push(Anomaly {
                severity: "critical".to_string(),
                service: "system".to_string(),
                anomaly_type: "systemic_failure".to_string(),
                description: format!("{} services are critical/dead simultaneously", critical_count + dead_count),
                suggested_action: "restart_bus".to_string(),
            });
        }

        anomalies
    }
}

impl Default for AnomalyDetector {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// AutoRemediator
// ---------------------------------------------------------------------------

pub struct AutoRemediator {
    history: HashMap<String, Vec<RemediationResult>>,
    backoff_until: HashMap<String, u64>,
    last_action: HashMap<String, u64>,
}

impl AutoRemediator {
    pub fn new() -> Self {
        Self {
            history: HashMap::new(),
            backoff_until: HashMap::new(),
            last_action: HashMap::new(),
        }
    }

    pub fn can_act(&self, target: &str) -> bool {
        let now = now_secs();
        self.backoff_until.get(target).map_or(true, |t| now >= *t)
    }

    pub fn remediate(&mut self, anomaly: &Anomaly) -> Option<RemediationResult> {
        if !self.can_act(&anomaly.service) {
            return None;
        }

        let action = match (anomaly.anomaly_type.as_str(), anomaly.severity.as_str()) {
            ("no_heartbeat", "warning") => RemediationAction {
                action_type: "restart".to_string(),
                target: anomaly.service.clone(),
                reason: anomaly.description.clone(),
                backoff_secs: 30,
            },
            ("no_heartbeat", "critical") => RemediationAction {
                action_type: "restart".to_string(),
                target: anomaly.service.clone(),
                reason: anomaly.description.clone(),
                backoff_secs: 60,
            },
            ("high_restart", _) => RemediationAction {
                action_type: "escalate".to_string(),
                target: anomaly.service.clone(),
                reason: anomaly.description.clone(),
                backoff_secs: 300,
            },
            ("memory_leak", _) => RemediationAction {
                action_type: "restart".to_string(),
                target: anomaly.service.clone(),
                reason: anomaly.description.clone(),
                backoff_secs: 120,
            },
            ("message_spike", _) => RemediationAction {
                action_type: "throttle".to_string(),
                target: anomaly.service.clone(),
                reason: anomaly.description.clone(),
                backoff_secs: 60,
            },
            ("systemic_failure", _) => RemediationAction {
                action_type: "restart".to_string(),
                target: "aura-bus".to_string(),
                reason: anomaly.description.clone(),
                backoff_secs: 30,
            },
            _ => RemediationAction {
                action_type: "monitor".to_string(),
                target: anomaly.service.clone(),
                reason: anomaly.description.clone(),
                backoff_secs: 30,
            },
        };

        let result = execute_action(&action);
        let ts = now_secs();
        self.backoff_until.insert(action.target.clone(), ts + action.backoff_secs);
        self.last_action.insert(action.target.clone(), ts);

        let record = RemediationResult {
            action: action.clone(),
            success: result.is_ok(),
            message: result.unwrap_or_else(|e| e),
            ts,
        };

        self.history.entry(action.target.clone()).or_default().push(record.clone());
        Some(record)
    }

    pub fn manual_remediate(&mut self, action: &RemediationAction) -> Option<RemediationResult> {
        if !self.can_act(&action.target) {
            return None;
        }
        let result = execute_action(action);
        let ts = now_secs();
        self.backoff_until.insert(action.target.clone(), ts + action.backoff_secs);
        let record = RemediationResult {
            action: action.clone(),
            success: result.is_ok(),
            message: result.unwrap_or_else(|e| e),
            ts,
        };
        self.history.entry(action.target.clone()).or_default().push(record.clone());
        Some(record)
    }

    pub fn history_for(&self, target: &str) -> Vec<RemediationResult> {
        self.history.get(target).cloned().unwrap_or_default()
    }

    pub fn history_map(&self) -> &HashMap<String, Vec<RemediationResult>> {
        &self.history
    }
}

impl Default for AutoRemediator {
    fn default() -> Self {
        Self::new()
    }
}

fn execute_action(action: &RemediationAction) -> Result<String, String> {
    match action.action_type.as_str() {
        "restart" => send_initctl_command(&format!("restart {}", action.target)),
        "throttle" => Ok(format!(
            "Throttle requested for {} (not yet implemented)",
            action.target
        )),
        "escalate" => Ok(format!(
            "Escalated: {} — manual intervention required",
            action.target
        )),
        "isolate" => Ok(format!(
            "Isolate requested for {} (not yet implemented)",
            action.target
        )),
        _ => Ok(format!("No-op action: {}", action.action_type)),
    }
}

// ---------------------------------------------------------------------------
// RootCauseAnalyzer
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct DependencyGraph {
    pub deps: HashMap<String, Vec<String>>,
    pub reverse: HashMap<String, Vec<String>>,
}

pub struct RootCauseAnalyzer {
    graph: DependencyGraph,
    toml_path: String,
}

impl RootCauseAnalyzer {
    pub fn new(toml_path: impl Into<String>) -> Self {
        let path = toml_path.into();
        let graph = load_dependency_graph(&path);
        Self { graph, toml_path: path }
    }

    pub fn refresh(&mut self) {
        self.graph = load_dependency_graph(&self.toml_path);
    }

    pub fn find_root_cause(&self, failed_services: &[String]) -> String {
        if failed_services.is_empty() {
            return "none".to_string();
        }

        if failed_services.contains(&"aura-bus".to_string()) {
            return "aura-bus".to_string();
        }

        for candidate in failed_services {
            let dependents: Vec<&String> = self
                .graph
                .reverse
                .get(candidate)
                .map(|v| v.iter().collect())
                .unwrap_or_default();

            let failed_dependents: Vec<_> = dependents.iter().filter(|d| failed_services.contains(d)).collect();

            if !failed_dependents.is_empty() {
                let candidate_deps = self.graph.deps.get(candidate).cloned().unwrap_or_default();
                if candidate_deps.iter().any(|d| failed_services.contains(d)) {
                    continue;
                }
                return candidate.clone();
            }
        }

        "unknown".to_string()
    }

    pub fn affected_by(&self, root: &str) -> Vec<String> {
        let mut visited = HashMap::new();
        let mut stack = vec![root.to_string()];
        while let Some(svc) = stack.pop() {
            if visited.contains_key(&svc) {
                continue;
            }
            visited.insert(svc.clone(), ());
            if let Some(deps) = self.graph.reverse.get(&svc) {
                for dep in deps {
                    stack.push(dep.clone());
                }
            }
        }
        visited.into_keys().filter(|k| k != root).collect()
    }

    pub fn generate_incident_report(
        &self,
        incident_id: &str,
        monitor: &HealthMonitor,
        remediation_history: &HashMap<String, Vec<RemediationResult>>,
    ) -> IncidentReport {
        let now = now_secs();
        let failed: Vec<String> = monitor
            .get_all_health()
            .into_iter()
            .filter(|h| h.state == HealthState::Critical || h.state == HealthState::Dead)
            .map(|h| h.name.clone())
            .collect();

        let root_cause = self.find_root_cause(&failed);
        let affected = if root_cause != "unknown" && root_cause != "none" {
            let mut aff = self.affected_by(&root_cause);
            aff.retain(|a| failed.contains(a));
            aff
        } else {
            failed.clone()
        };

        let mut timeline = Vec::new();
        for name in &failed {
            if let Some(health) = monitor.get_health(name) {
                timeline.push(IncidentEvent {
                    ts: health.last_heartbeat,
                    event: format!("{:?}", health.state),
                    service: name.clone(),
                });
            }
        }
        timeline.sort_by_key(|e| e.ts);

        let mut actions = Vec::new();
        for (target, history) in remediation_history {
            for rec in history.iter().rev().take(5) {
                actions.push(format!(
                    "{}: {} {} — {}",
                    rec.ts, rec.action.action_type, target, rec.message
                ));
            }
        }

        IncidentReport {
            incident_id: incident_id.to_string(),
            started_at: timeline.first().map(|e| e.ts).unwrap_or(now),
            resolved_at: if failed.is_empty() { Some(now) } else { None },
            root_cause,
            affected_services: affected,
            timeline,
            remediation_actions: actions,
        }
    }
}

fn load_dependency_graph(path: &str) -> DependencyGraph {
    let mut graph = DependencyGraph::default();
    let dir = std::path::Path::new(path);
    if !dir.exists() {
        return graph;
    }

    let entries = match std::fs::read_dir(dir) {
        Ok(d) => d,
        Err(_) => return graph,
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&p) {
            if let Some(name) = parse_toml_field(&text, "name") {
                let deps = parse_toml_array(&text, "depends_on");
                graph.deps.insert(name.clone(), deps.clone());
                for dep in deps {
                    graph.reverse.entry(dep).or_default().push(name.clone());
                }
            }
        }
    }
    graph
}

fn parse_toml_field(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        let prefix1 = format!("{} = \"", key);
        let prefix2 = format!("{}=\"", key);
        if let Some(rest) = line.strip_prefix(&prefix1).or_else(|| line.strip_prefix(&prefix2)) {
            let val = rest.trim_end_matches('"').to_string();
            return Some(val);
        }
    }
    None
}

fn parse_toml_array(text: &str, key: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut in_array = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if !in_array {
            let prefix1 = format!("{} = [", key);
            let prefix2 = format!("{}=[", key);
            if let Some(rest) = trimmed.strip_prefix(&prefix1).or_else(|| trimmed.strip_prefix(&prefix2)) {
                in_array = true;
                let rest = rest.strip_prefix('[').unwrap_or(rest);
                for item in rest.split(',') {
                    let item = item.trim().trim_matches('"').trim_matches('\'').to_string();
                    if !item.is_empty() && item != "]" {
                        result.push(item);
                    }
                }
                if trimmed.ends_with(']') && !trimmed.ends_with("=[") {
                    in_array = false;
                }
            }
        } else {
            for item in trimmed.split(',') {
                let item = item.trim().trim_matches('"').trim_matches('\'').to_string();
                if !item.is_empty() && item != "]" {
                    result.push(item);
                }
            }
            if trimmed.ends_with(']') {
                in_array = false;
            }
        }
    }
    result
}

// ---------------------------------------------------------------------------
// Predictive maintenance
// ---------------------------------------------------------------------------

pub fn generate_insights(monitor: &HealthMonitor) -> Vec<HealthInsight> {
    let mut insights = Vec::new();
    let now = now_secs();

    if let Ok(usage) = read_disk_usage("/") {
        if usage > 85.0 {
            insights.push(HealthInsight {
                severity: "warning".to_string(),
                category: "disk".to_string(),
                message: format!("Disk usage at {:.1}% — services may fail soon.", usage),
                ts: now,
            });
        }
    }

    if let Ok((total, free)) = read_memory_info() {
        let pct_free = if total > 0 {
            (free as f64 / total as f64) * 100.0
        } else {
            100.0
        };
        if pct_free < 10.0 {
            insights.push(HealthInsight {
                severity: "critical".to_string(),
                category: "memory".to_string(),
                message: format!("System memory critically low: {}MB free of {}MB", free, total),
                ts: now,
            });
        } else if pct_free < 20.0 {
            insights.push(HealthInsight {
                severity: "warning".to_string(),
                category: "memory".to_string(),
                message: format!("System memory low: {}MB free of {}MB", free, total),
                ts: now,
            });
        }
    }

    if let Ok(load) = read_load_average() {
        if load > 10.0 {
            insights.push(HealthInsight {
                severity: "warning".to_string(),
                category: "load".to_string(),
                message: format!("System load average is {:.2} — services may be sluggish.", load),
                ts: now,
            });
        }
    }

    for health in monitor.get_all_health() {
        if health.restart_count >= 3 {
            insights.push(HealthInsight {
                severity: "warning".to_string(),
                category: "stability".to_string(),
                message: format!(
                    "Service {} has crashed {} times — check logs for OOM or config errors.",
                    health.name, health.restart_count
                ),
                ts: now,
            });
        }
    }

    insights
}
