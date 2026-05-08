//! Dependency graph and topological sorting for service startup order

use crate::service::{BootPhase, ServiceConfig};
use crate::InitError;
use std::collections::{HashMap, VecDeque};
use std::path::Path;

/// A dependency graph built from service definitions.
pub struct DependencyGraph {
    pub services: Vec<ServiceConfig>,
    pub order: Vec<String>,
}

impl DependencyGraph {
    /// Load all `service.toml` files from a directory and build the graph.
    pub fn load_from_dir(dir: &str) -> Result<Self, InitError> {
        let path = Path::new(dir);
        if !path.exists() {
            return Ok(Self {
                services: Vec::new(),
                order: Vec::new(),
            });
        }

        let mut services = Vec::new();
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("toml") {
                match ServiceConfig::from_toml(&p) {
                    Ok(cfg) => {
                        log::debug!("Loaded service: {} from {}", cfg.name, p.display());
                        services.push(cfg);
                    }
                    Err(e) => {
                        log::error!("Failed to load {}: {e}", p.display());
                    }
                }
            }
        }

        let order = Self::topological_sort(&services)?;
        Ok(Self { services, order })
    }

    /// Return services in boot phase order, then dependency order within each phase.
    pub fn by_phase(&self) -> HashMap<BootPhase, Vec<&ServiceConfig>> {
        let mut map: HashMap<BootPhase, Vec<&ServiceConfig>> = HashMap::new();
        for name in &self.order {
            if let Some(svc) = self.services.iter().find(|s| &s.name == name) {
                map.entry(svc.phase.clone()).or_default().push(svc);
            }
        }
        map
    }

    /// Return services in strict startup order (phase order, then dep order).
    pub fn ordered_services(&self) -> Vec<&ServiceConfig> {
        let mut result = Vec::new();
        let mut phases: Vec<_> = self.by_phase().into_iter().collect();
        phases.sort_by(|a, b| a.0.cmp(&b.0));
        for (_, svcs) in phases {
            result.extend(svcs);
        }
        result
    }

    /// Kahn's algorithm for topological sort; detects cycles.
    fn topological_sort(services: &[ServiceConfig]) -> Result<Vec<String>, InitError> {
        let mut in_degree: HashMap<String, usize> = HashMap::new();
        let mut adj: HashMap<String, Vec<String>> = HashMap::new();

        // Initialize all services
        for svc in services {
            in_degree.entry(svc.name.clone()).or_insert(0);
            adj.entry(svc.name.clone()).or_default();
            for dep in &svc.depends_on {
                adj.entry(dep.clone()).or_default().push(svc.name.clone());
                *in_degree.entry(svc.name.clone()).or_insert(0) += 1;
            }
        }

        // Also register deps that may not have their own config
        for svc in services {
            for dep in &svc.depends_on {
                in_degree.entry(dep.clone()).or_insert(0);
                adj.entry(dep.clone()).or_default();
            }
        }

        let mut queue: VecDeque<String> = in_degree
            .iter()
            .filter(|(_, deg)| **deg == 0)
            .map(|(name, _)| name.clone())
            .collect();

        let mut order = Vec::new();

        while let Some(node) = queue.pop_front() {
            order.push(node.clone());
            if let Some(neighbors) = adj.get(&node) {
                for neighbor in neighbors {
                    if let Some(deg) = in_degree.get_mut(neighbor) {
                        *deg -= 1;
                        if *deg == 0 {
                            queue.push_back(neighbor.clone());
                        }
                    }
                }
            }
        }

        if order.len() != in_degree.len() {
            let mut cycle = Vec::new();
            for (name, deg) in &in_degree {
                if *deg > 0 {
                    cycle.push(name.clone());
                }
            }
            return Err(InitError::DependencyFailed(
                format!("circular dependency detected among: {}", cycle.join(", ")),
                String::new(),
            ));
        }

        Ok(order)
    }

    /// Reverse dependency order (for shutdown).
    pub fn reverse_order(&self) -> Vec<String> {
        let mut rev = self.order.clone();
        rev.reverse();
        rev
    }
}
