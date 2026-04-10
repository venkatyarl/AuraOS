//! LLM Router — selects the best available inference endpoint
//!
//! Selection priority:
//!   1. Local model (localhost:55000) — zero network hops
//!   2. James (64GB) — best for large context / complex reasoning
//!   3. Marcus / Sophie / Priya (32GB) — load-balanced round-robin
//!
//! The router probes all endpoints concurrently on first use and
//! re-probes every PROBE_INTERVAL_SECS seconds in the background.

use crate::{
    GenerateRequest, GenerateResponse, LlmError,
    client::LlmClient,
    endpoint::{ModelEndpoint, NodeCapacity, fleet_endpoints},
};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const PROBE_INTERVAL_SECS: u64 = 30;

/// Configuration for the router
#[derive(Debug, Clone)]
pub struct RouterConfig {
    /// Require tool support (skip nodes that don't support function calling)
    pub require_tools: bool,
    /// Minimum context size needed for this request
    pub min_context_size: usize,
    /// Prefer highest-capacity node regardless of latency
    pub prefer_high_capacity: bool,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            require_tools: false,
            min_context_size: 4096,
            prefer_high_capacity: false,
        }
    }
}

/// Manages fleet endpoints and routes generation requests to the best node
pub struct LlmRouter {
    client: Arc<LlmClient>,
    endpoints: Arc<Mutex<Vec<ModelEndpoint>>>,
    last_probe: Arc<Mutex<Option<Instant>>>,
}

impl LlmRouter {
    /// Create a router with the default fleet endpoints
    pub fn new() -> Self {
        Self {
            client: Arc::new(LlmClient::new()),
            endpoints: Arc::new(Mutex::new(fleet_endpoints())),
            last_probe: Arc::new(Mutex::new(None)),
        }
    }

    /// Create with custom endpoints (useful for testing)
    pub fn with_endpoints(endpoints: Vec<ModelEndpoint>) -> Self {
        Self {
            client: Arc::new(LlmClient::new()),
            endpoints: Arc::new(Mutex::new(endpoints)),
            last_probe: Arc::new(Mutex::new(None)),
        }
    }

    /// Generate a response, automatically selecting the best available endpoint.
    /// Retries on the next-best endpoint if the first fails.
    pub async fn generate(
        &self,
        req: &GenerateRequest,
        config: RouterConfig,
    ) -> Result<GenerateResponse, LlmError> {
        self.maybe_probe().await;

        let candidates = self.rank_endpoints(&config);
        if candidates.is_empty() {
            return Err(LlmError::NoEndpointsAvailable);
        }

        let mut last_err = String::new();

        // Try each candidate in priority order
        for endpoint_name in &candidates {
            let endpoint = {
                let eps = self.endpoints.lock().unwrap();
                eps.iter().find(|e| &e.name == endpoint_name).cloned()
            };

            if let Some(ep) = endpoint {
                log::info!("LLM routing to: {} ({})", ep.name, ep.base_url);
                match self.client.generate(&ep, req).await {
                    Ok(resp) => {
                        log::info!(
                            "LLM response from {} — {} tokens, {:?}",
                            resp.endpoint_used,
                            resp.tokens_used,
                            resp.finish_reason
                        );
                        return Ok(resp);
                    }
                    Err(e) => {
                        log::warn!("LLM endpoint {} failed: {}", ep.name, e);
                        // Mark unhealthy
                        let mut eps = self.endpoints.lock().unwrap();
                        if let Some(ep_mut) = eps.iter_mut().find(|e| e.name == ep.name) {
                            ep_mut.healthy = false;
                        }
                        last_err = e.to_string();
                    }
                }
            }
        }

        Err(LlmError::AllFailed(last_err))
    }

    /// Generate using system tools automatically included
    pub async fn generate_with_tools(
        &self,
        req: GenerateRequest,
    ) -> Result<GenerateResponse, LlmError> {
        let req = if req.tools.is_empty() {
            let mut r = req;
            r.tools = crate::tools::system_tools();
            r
        } else {
            req
        };

        self.generate(
            &req,
            RouterConfig { require_tools: true, ..Default::default() },
        )
        .await
    }

    /// Return endpoint names in preference order for this config
    fn rank_endpoints(&self, config: &RouterConfig) -> Vec<String> {
        let eps = self.endpoints.lock().unwrap();

        let mut candidates: Vec<&ModelEndpoint> = eps
            .iter()
            .filter(|e| {
                e.healthy
                    && e.context_size >= config.min_context_size
                    && (!config.require_tools || e.supports_tools)
            })
            .collect();

        if config.prefer_high_capacity {
            // Sort by capacity tier first, then latency
            candidates.sort_by_key(|e| {
                let cap_rank = match e.capacity {
                    NodeCapacity::Local => 1,
                    NodeCapacity::High => 0,
                    NodeCapacity::Standard => 2,
                };
                (cap_rank, e.last_latency_ms.unwrap_or(9999))
            });
        } else {
            // Default: local first, then by routing score
            candidates.sort_by_key(|e| e.routing_score());
        }

        candidates.iter().map(|e| e.name.clone()).collect()
    }

    /// Probe all endpoints concurrently if the probe interval has elapsed
    async fn maybe_probe(&self) {
        let needs_probe = {
            let last = self.last_probe.lock().unwrap();
            last.map(|t| t.elapsed() > Duration::from_secs(PROBE_INTERVAL_SECS))
                .unwrap_or(true)
        };

        if !needs_probe {
            return;
        }

        let endpoint_list: Vec<ModelEndpoint> = {
            self.endpoints.lock().unwrap().clone()
        };

        let client = Arc::clone(&self.client);
        let endpoints_ref = Arc::clone(&self.endpoints);

        // Probe all concurrently
        let mut probe_handles = vec![];
        for ep in endpoint_list {
            let c = Arc::clone(&client);
            probe_handles.push(tokio::spawn(async move {
                let latency = c.probe(&ep).await;
                (ep.name.clone(), latency)
            }));
        }

        let results = futures::future::join_all(probe_handles).await;

        {
            let mut eps = endpoints_ref.lock().unwrap();
            for result in results.into_iter().flatten() {
                let (name, latency) = result;
                if let Some(ep) = eps.iter_mut().find(|e| e.name == name) {
                    ep.healthy = latency.is_some();
                    ep.last_latency_ms = latency;
                    if ep.healthy {
                        log::debug!(
                            "Fleet probe: {} — {}ms",
                            ep.name,
                            latency.unwrap_or(0)
                        );
                    } else {
                        log::debug!("Fleet probe: {} — unreachable", ep.name);
                    }
                }
            }
        }

        *self.last_probe.lock().unwrap() = Some(Instant::now());
    }
}

impl Default for LlmRouter {
    fn default() -> Self {
        Self::new()
    }
}
