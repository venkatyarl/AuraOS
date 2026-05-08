//! AuraOS LLM Abstraction Crate
//!
//! Multi-backend, multi-model LLM inference for AuraOS.
//! Automatically detects hardware and selects optimal backend.
//!
//! # Architecture
//! - Hardware detection: Metal, CUDA, ROCm, Vulkan, CPU SIMD
//! - Model registry: GGUF models with auto-selection based on hardware
//! - Backend abstraction: llama.cpp server (subprocess + HTTP)
//! - Future backends: candle, ONNX Runtime, vLLM

pub mod hardware;
pub mod model;
pub mod backend;

pub use hardware::{ComputeBackend, HardwareInfo};
pub use model::{ModelInfo, ModelRegistry, ModelFamily, QuantLevel};
pub use backend::{LlmBackend, InferenceRequest, InferenceResponse, ServerConfig};
