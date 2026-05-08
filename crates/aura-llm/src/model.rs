//! Model registry for LLM models
//!
//! Manages GGUF model files:
//! - Download from HuggingFace or custom URLs
//! - Verify checksums
//! - Track model metadata (params, context size, quant)
//! - Select optimal model for available hardware

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Known model families with size tiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelFamily {
    Llama,
    Mistral,
    Qwen,
    Phi,
    Gemma,
    Custom,
}

/// Quantization level — lower = smaller/faster, higher = more accurate
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuantLevel {
    Q4_0,   // ~4-bit, fastest, lowest quality
    Q4_K_M, // ~4.5-bit, good balance
    Q5_K_M, // ~5.5-bit, better quality
    Q6_K,   // ~6-bit, high quality
    Q8_0,   // ~8-bit, near-fp16 quality
    F16,    // 16-bit float
    F32,    // 32-bit float
}

impl QuantLevel {
    pub fn bits_per_weight(&self) -> f32 {
        match self {
            QuantLevel::Q4_0 => 4.0,
            QuantLevel::Q4_K_M => 4.5,
            QuantLevel::Q5_K_M => 5.5,
            QuantLevel::Q6_K => 6.0,
            QuantLevel::Q8_0 => 8.0,
            QuantLevel::F16 => 16.0,
            QuantLevel::F32 => 32.0,
        }
    }

    pub fn size_estimate_mb(&self, params_b: f32) -> u64 {
        let bytes = params_b * 1e9 * self.bits_per_weight() / 8.0;
        (bytes / 1024.0 / 1024.0) as u64
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub family: ModelFamily,
    pub params_b: f32,
    pub quant: QuantLevel,
    pub context_length: u32,
    pub url: String,
    pub sha256: Option<String>,
    pub description: String,
}

impl ModelInfo {
    pub fn estimated_size_mb(&self) -> u64 {
        self.quant.size_estimate_mb(self.params_b)
    }

    pub fn filename(&self) -> String {
        format!("{}.gguf", self.id.replace('/', "-"))
    }
}

/// Registry of known models and their local paths
pub struct ModelRegistry {
    models_dir: PathBuf,
    models: HashMap<String, ModelInfo>,
}

impl ModelRegistry {
    pub fn new() -> Self {
        let models_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("auraos/models");
        let _ = std::fs::create_dir_all(&models_dir);

        let mut registry = Self {
            models_dir,
            models: HashMap::new(),
        };
        registry.register_defaults();
        registry
    }

    pub fn models_dir(&self) -> &Path {
        &self.models_dir
    }

    pub fn register(&mut self, model: ModelInfo) {
        self.models.insert(model.id.clone(), model);
    }

    pub fn get(&self, id: &str) -> Option<&ModelInfo> {
        self.models.get(id)
    }

    pub fn list(&self) -> Vec<&ModelInfo> {
        self.models.values().collect()
    }

    pub fn local_path(&self, id: &str) -> Option<PathBuf> {
        self.get(id).map(|m| self.models_dir.join(m.filename()))
    }

    pub fn is_downloaded(&self, id: &str) -> bool {
        self.local_path(id).map(|p| p.exists()).unwrap_or(false)
    }

    /// Recommend a model based on available RAM/VRAM
    pub fn recommend(&self, ram_mb: u64, vram_mb: Option<u64>, prefer_quality: bool) -> Option<&ModelInfo> {
        let available_mb = vram_mb.unwrap_or(ram_mb * 7 / 10); // Use 70% of RAM if no VRAM

        let mut candidates: Vec<&ModelInfo> = self.models.values()
            .filter(|m| {
                let size = m.estimated_size_mb();
                // Need 1.2x model size for working memory
                size * 12 / 10 <= available_mb
            })
            .collect();

        if prefer_quality {
            // Sort by params (larger first), then by quantization quality
            candidates.sort_by(|a, b| {
                let size_cmp = b.params_b.partial_cmp(&a.params_b).unwrap();
                if size_cmp != std::cmp::Ordering::Equal {
                    return size_cmp;
                }
                b.quant.bits_per_weight().partial_cmp(&a.quant.bits_per_weight()).unwrap()
            });
        } else {
            // Sort by speed (smaller first, lower quant first)
            candidates.sort_by(|a, b| {
                a.estimated_size_mb().cmp(&b.estimated_size_mb())
            });
        }

        candidates.into_iter().next()
    }

    fn register_defaults(&mut self) {
        // Small, fast models for quick inference
        self.register(ModelInfo {
            id: "llama-3.2-1b-q4".to_string(),
            name: "Llama 3.2 1B Q4".to_string(),
            family: ModelFamily::Llama,
            params_b: 1.0,
            quant: QuantLevel::Q4_K_M,
            context_length: 128000,
            url: "https://huggingface.co/bartowski/Llama-3.2-1B-Instruct-GGUF/resolve/main/Llama-3.2-1B-Instruct-Q4_K_M.gguf".to_string(),
            sha256: None,
            description: "Fast, small model for quick responses".to_string(),
        });

        self.register(ModelInfo {
            id: "llama-3.2-3b-q4".to_string(),
            name: "Llama 3.2 3B Q4".to_string(),
            family: ModelFamily::Llama,
            params_b: 3.0,
            quant: QuantLevel::Q4_K_M,
            context_length: 128000,
            url: "https://huggingface.co/bartowski/Llama-3.2-3B-Instruct-GGUF/resolve/main/Llama-3.2-3B-Instruct-Q4_K_M.gguf".to_string(),
            sha256: None,
            description: "Balanced speed and quality".to_string(),
        });

        // Medium models for better quality
        self.register(ModelInfo {
            id: "qwen2.5-7b-q4".to_string(),
            name: "Qwen 2.5 7B Q4".to_string(),
            family: ModelFamily::Qwen,
            params_b: 7.0,
            quant: QuantLevel::Q4_K_M,
            context_length: 32768,
            url: "https://huggingface.co/bartowski/Qwen2.5-7B-Instruct-GGUF/resolve/main/Qwen2.5-7B-Instruct-Q4_K_M.gguf".to_string(),
            sha256: None,
            description: "Good quality for most tasks".to_string(),
        });

        // High quality for powerful hardware
        self.register(ModelInfo {
            id: "llama-3.1-8b-q5".to_string(),
            name: "Llama 3.1 8B Q5".to_string(),
            family: ModelFamily::Llama,
            params_b: 8.0,
            quant: QuantLevel::Q5_K_M,
            context_length: 128000,
            url: "https://huggingface.co/bartowski/Meta-Llama-3.1-8B-Instruct-GGUF/resolve/main/Meta-Llama-3.1-8B-Instruct-Q5_K_M.gguf".to_string(),
            sha256: None,
            description: "High quality, requires more VRAM".to_string(),
        });

        // Tiny models for very constrained hardware
        self.register(ModelInfo {
            id: "phi-3-mini-q4".to_string(),
            name: "Phi-3 Mini Q4".to_string(),
            family: ModelFamily::Phi,
            params_b: 3.8,
            quant: QuantLevel::Q4_K_M,
            context_length: 128000,
            url: "https://huggingface.co/bartowski/Phi-3-mini-4k-instruct-GGUF/resolve/main/Phi-3-mini-4k-instruct-Q4_K_M.gguf".to_string(),
            sha256: None,
            description: "Microsoft Phi-3, efficient architecture".to_string(),
        });
    }
}

mod dirs {
    pub fn data_dir() -> Option<std::path::PathBuf> {
        std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| {
                    let mut path = std::path::PathBuf::from(home);
                    path.push(".local/share");
                    path
                })
            })
    }
}
