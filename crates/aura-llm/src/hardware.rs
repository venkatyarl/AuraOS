//! Hardware detection for LLM inference
//!
//! Automatically detects the best compute backend available:
//! - Metal (Apple Silicon / macOS)
//! - CUDA (NVIDIA GPUs)
//! - ROCm (AMD GPUs on Linux)
//! - Vulkan (cross-platform GPU)
//! - CPU with SIMD optimizations (AVX, AVX2, NEON)

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComputeBackend {
    /// Apple Metal (M1/M2/M3/M4, macOS/iOS)
    Metal,
    /// NVIDIA CUDA
    Cuda,
    /// AMD ROCm
    Rocm,
    /// Vulkan compute
    Vulkan,
    /// CPU with AVX512
    CpuAvx512,
    /// CPU with AVX2
    CpuAvx2,
    /// CPU with AVX
    CpuAvx,
    /// CPU with NEON (ARM)
    CpuNeon,
    /// Generic CPU
    Cpu,
}

impl ComputeBackend {
    pub fn name(&self) -> &'static str {
        match self {
            ComputeBackend::Metal => "metal",
            ComputeBackend::Cuda => "cuda",
            ComputeBackend::Rocm => "rocm",
            ComputeBackend::Vulkan => "vulkan",
            ComputeBackend::CpuAvx512 => "cpu-avx512",
            ComputeBackend::CpuAvx2 => "cpu-avx2",
            ComputeBackend::CpuAvx => "cpu-avx",
            ComputeBackend::CpuNeon => "cpu-neon",
            ComputeBackend::Cpu => "cpu",
        }
    }

    pub fn llama_cpp_flag(&self) -> &'static str {
        match self {
            ComputeBackend::Metal => "--gpu-layers", // -ngl
            ComputeBackend::Cuda => "--gpu-layers",
            ComputeBackend::Rocm => "--gpu-layers",
            ComputeBackend::Vulkan => "--gpu-layers",
            ComputeBackend::CpuAvx512 => "",
            ComputeBackend::CpuAvx2 => "",
            ComputeBackend::CpuAvx => "",
            ComputeBackend::CpuNeon => "",
            ComputeBackend::Cpu => "",
        }
    }

    pub fn is_gpu(&self) -> bool {
        matches!(self, ComputeBackend::Metal | ComputeBackend::Cuda | ComputeBackend::Rocm | ComputeBackend::Vulkan)
    }

    pub fn priority(&self) -> u8 {
        // Higher = preferred
        match self {
            ComputeBackend::Metal => 100,
            ComputeBackend::Cuda => 90,
            ComputeBackend::Rocm => 80,
            ComputeBackend::Vulkan => 70,
            ComputeBackend::CpuAvx512 => 60,
            ComputeBackend::CpuAvx2 => 50,
            ComputeBackend::CpuNeon => 45,
            ComputeBackend::CpuAvx => 40,
            ComputeBackend::Cpu => 10,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub backend: ComputeBackend,
    pub device_name: Option<String>,
    pub vram_mb: Option<u64>,
    pub cpu_cores: usize,
    pub ram_mb: u64,
    pub os: String,
    pub arch: String,
}

impl HardwareInfo {
    pub fn detect() -> Self {
        let backend = detect_best_backend();
        let device_name = detect_gpu_name(&backend);
        let vram_mb = detect_vram_mb(&backend);
        let cpu_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        let ram_mb = detect_ram_mb();
        let os = detect_os();
        let arch = detect_arch();

        log::info!(
            "Hardware detected: backend={:?}, device={:?}, vram={:?}MB, cores={}, ram={}MB",
            backend, device_name, vram_mb, cpu_cores, ram_mb
        );

        HardwareInfo { backend, device_name, vram_mb, cpu_cores, ram_mb, os, arch }
    }

    /// Recommend GPU layers for a model based on available VRAM
    pub fn recommended_gpu_layers(&self, model_size_mb: u64) -> u32 {
        if !self.backend.is_gpu() {
            return 0;
        }

        let vram = self.vram_mb.unwrap_or(0);
        if vram == 0 {
            return 0;
        }

        // Rough heuristic: each layer needs ~VRAM proportional to model size
        // A 7B model has ~32 layers and needs ~4GB for full offload
        // So ~125MB per layer for 7B
        let layers_mb = model_size_mb / 32; // rough estimate
        if layers_mb == 0 {
            return 999; // offload all if model is tiny
        }

        let max_layers = (vram * 8 / 10) / layers_mb; // use 80% of VRAM
        max_layers.min(999) as u32
    }
}

fn detect_best_backend() -> ComputeBackend {
    // Priority order: Metal > CUDA > ROCm > Vulkan > CPU SIMD

    #[cfg(target_os = "macos")]
    {
        if detect_metal() {
            return ComputeBackend::Metal;
        }
    }

    if detect_cuda() {
        return ComputeBackend::Cuda;
    }

    if detect_rocm() {
        return ComputeBackend::Rocm;
    }

    if detect_vulkan() {
        return ComputeBackend::Vulkan;
    }

    detect_cpu_backend()
}

#[cfg(target_os = "macos")]
fn detect_metal() -> bool {
    // Check for Apple Silicon
    if detect_arch() == "aarch64" {
        return true;
    }
    // Intel Macs with Metal-capable GPUs
    if std::path::Path::new("/System/Library/Frameworks/Metal.framework").exists() {
        return true;
    }
    false
}

#[cfg(not(target_os = "macos"))]
fn detect_metal() -> bool {
    false
}

fn detect_cuda() -> bool {
    // Check for NVIDIA driver
    if std::path::Path::new("/dev/nvidia0").exists() {
        return true;
    }
    // Check for nvidia-smi
    if which::which("nvidia-smi").is_ok() {
        return true;
    }
    // Check CUDA libraries
    for lib in ["/usr/local/cuda/lib64/libcudart.so", "/usr/lib/x86_64-linux-gnu/libcuda.so"] {
        if std::path::Path::new(lib).exists() {
            return true;
        }
    }
    false
}

fn detect_rocm() -> bool {
    if std::path::Path::new("/dev/kfd").exists() {
        return true;
    }
    if which::which("rocminfo").is_ok() {
        return true;
    }
    false
}

fn detect_vulkan() -> bool {
    if which::which("vulkaninfo").is_ok() {
        return true;
    }
    // Check for Vulkan loader
    for lib in ["/usr/lib/x86_64-linux-gnu/libvulkan.so", "/usr/lib/libvulkan.so"] {
        if std::path::Path::new(lib).exists() {
            return true;
        }
    }
    false
}

fn detect_cpu_backend() -> ComputeBackend {
    #[cfg(target_arch = "aarch64")]
    {
        ComputeBackend::CpuNeon
    }

    #[cfg(target_arch = "x86_64")]
    {
        use raw_cpuid::CpuId;
        let cpuid = CpuId::new();

        if let Some(features) = cpuid.get_feature_info() {
            if features.has_avx512f() {
                return ComputeBackend::CpuAvx512;
            }
            if features.has_avx2() {
                return ComputeBackend::CpuAvx2;
            }
            if features.has_avx() {
                return ComputeBackend::CpuAvx;
            }
        }
        ComputeBackend::Cpu
    }

    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        ComputeBackend::Cpu
    }
}

fn detect_gpu_name(backend: &ComputeBackend) -> Option<String> {
    match backend {
        ComputeBackend::Cuda => {
            if let Ok(output) = std::process::Command::new("nvidia-smi")
                .args(["--query-gpu=name", "--format=csv,noheader"])
                .output()
            {
                if output.status.success() {
                    return Some(String::from_utf8_lossy(&output.stdout).trim().to_string());
                }
            }
            None
        }
        ComputeBackend::Metal => {
            #[cfg(target_os = "macos")]
            {
                if let Ok(output) = std::process::Command::new("system_profiler")
                    .args(["SPDisplaysDataType", "-json"])
                    .output()
                {
                    // Try to extract GPU name from JSON
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
                        if let Some(gpu) = json.get("SPDisplaysDataType")
                            .and_then(|a| a.as_array())
                            .and_then(|a| a.first())
                            .and_then(|g| g.get("sppci_model").or_else(|| g.get("_name")))
                            .and_then(|n| n.as_str())
                        {
                            return Some(gpu.to_string());
                        }
                    }
                }
            }
            Some("Apple GPU".to_string())
        }
        ComputeBackend::Rocm => {
            if let Ok(output) = std::process::Command::new("rocminfo")
                .output()
            {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if line.contains("Marketing Name:") {
                        return Some(line.split(':').nth(1).unwrap_or("AMD GPU").trim().to_string());
                    }
                }
            }
            Some("AMD GPU".to_string())
        }
        _ => None,
    }
}

fn detect_vram_mb(backend: &ComputeBackend) -> Option<u64> {
    match backend {
        ComputeBackend::Cuda => {
            if let Ok(output) = std::process::Command::new("nvidia-smi")
                .args(["--query-gpu=memory.total", "--format=csv,noheader,nounits"])
                .output()
            {
                if output.status.success() {
                    let s = String::from_utf8_lossy(&output.stdout);
                    return s.trim().parse::<u64>().ok().map(|mb| mb);
                }
            }
            None
        }
        ComputeBackend::Metal => {
            #[cfg(target_os = "macos")]
            {
                // Unified memory on Apple Silicon
                if let Ok(output) = std::process::Command::new("sysctl")
                    .args(["-n", "hw.memsize"])
                    .output()
                {
                    if output.status.success() {
                        let bytes = String::from_utf8_lossy(&output.stdout)
                            .trim().parse::<u64>().unwrap_or(0);
                        return Some(bytes / 1024 / 1024);
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn detect_ram_mb() -> u64 {
    #[cfg(target_os = "linux")]
    {
        if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
            for line in content.lines() {
                if line.starts_with("MemTotal:") {
                    let kb: u64 = line.split_whitespace()
                        .nth(1)
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0);
                    return kb / 1024;
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
        {
            if output.status.success() {
                let bytes = String::from_utf8_lossy(&output.stdout)
                    .trim().parse::<u64>().unwrap_or(0);
                return bytes / 1024 / 1024;
            }
        }
    }
    4096 // default assumption
}

fn detect_os() -> String {
    #[cfg(target_os = "linux")]
    {
        if let Ok(content) = std::fs::read_to_string("/etc/os-release") {
            for line in content.lines() {
                if line.starts_with("PRETTY_NAME=") {
                    return line.trim_start_matches("PRETTY_NAME=")
                        .trim_matches('"')
                        .to_string();
                }
            }
        }
        "Linux".to_string()
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("sw_vers")
            .arg("-productVersion")
            .output()
        {
            let ver = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return format!("macOS {}", ver);
        }
        "macOS".to_string()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        std::env::consts::OS.to_string()
    }
}

fn detect_arch() -> String {
    std::env::consts::ARCH.to_string()
}

// Minimal which implementation to avoid extra deps
mod which {
    pub fn which(name: &str) -> Result<std::path::PathBuf, ()> {
        if let Ok(paths) = std::env::var("PATH") {
            for path in paths.split(':') {
                let full = std::path::Path::new(path).join(name);
                if full.exists() {
                    return Ok(full);
                }
            }
        }
        Err(())
    }
}
