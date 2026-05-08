//! AuraOS Agent Sandbox — isolated environments for safe agent operation
//!
//! Provides directory isolation, Linux chroot+rlimit, capability filtering,
//! audit trails, and the foundation for computer-use agent action loops.

use aura_bus::protocol::now_secs;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use thiserror::Error;

// ---------------------------------------------------------------------------
// Configuration
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxConfig {
    pub id: String,
    pub name: String,
    pub agent: String,
    pub capabilities: Vec<serde_json::Value>,
    pub fs_view: FsView,
    pub resource_limits: ResourceLimits,
    pub audit_policy: AuditPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsView {
    pub root: String,
    pub read_only: bool,
    pub allowed_paths: Vec<String>,
    pub hidden_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceLimits {
    pub max_cpu_percent: Option<u32>,
    pub max_memory_mb: Option<u32>,
    pub max_disk_mb: Option<u32>,
    pub max_network_domains: Vec<String>,
    pub max_duration_secs: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditPolicy {
    pub log_all_actions: bool,
    pub log_file_access: bool,
    pub log_network_access: bool,
    pub log_bus_messages: bool,
}

// ---------------------------------------------------------------------------
// Sandbox State
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SandboxState {
    Creating,
    Running { started_at: u64, pid: u32 },
    Stopped { exit_code: i32 },
    Failed { reason: String },
}

// ---------------------------------------------------------------------------
// Agent Action Loop (stub)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentAction {
    Click { x: u32, y: u32 },
    Type { text: String },
    Scroll { direction: String, amount: u32 },
    KeyPress { key: String, modifiers: Vec<String> },
    Execute { command: String, args: Vec<String> },
    Wait { ms: u32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenState {
    pub description: String,
    pub available_actions: Vec<AgentAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub success: bool,
    pub message: String,
}

/// Interface for future computer-use agents.
/// Implementors receive screen state and output sandboxed actions.
pub trait AgentActionLoop: Send {
    fn observe(&mut self, screen: &ScreenState) -> AgentAction;
    fn act(&mut self, action: &AgentAction) -> Result<ActionResult, String>;
    fn reset(&mut self);
}

// ---------------------------------------------------------------------------
// Audit
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: u64,
    pub sandbox_id: String,
    pub action: String,
    pub target: String,
    pub result: String,
}

pub struct SandboxAudit {
    sandbox_id: String,
    path: PathBuf,
}

impl SandboxAudit {
    pub fn new(sandbox_id: impl Into<String>) -> Self {
        let id = sandbox_id.into();
        let path = sandbox_dir(&id).join("audit.log");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        Self {
            sandbox_id: id,
            path,
        }
    }

    pub fn log(
        &self,
        action: impl Into<String>,
        target: impl Into<String>,
        result: impl Into<String>,
    ) {
        let entry = AuditEntry {
            timestamp: now_secs(),
            sandbox_id: self.sandbox_id.clone(),
            action: action.into(),
            target: target.into(),
            result: result.into(),
        };
        let line = match serde_json::to_string(&entry) {
            Ok(s) => s,
            Err(e) => {
                log::warn!("[sandbox] Failed to serialize audit entry: {e}");
                return;
            }
        };
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = writeln!(file, "{line}");
        }
    }

    pub fn recent(&self, limit: usize) -> Vec<AuditEntry> {
        match std::fs::read_to_string(&self.path) {
            Ok(content) => content
                .lines()
                .filter_map(|line| serde_json::from_str::<AuditEntry>(line).ok())
                .rev()
                .take(limit)
                .collect(),
            Err(_) => Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[derive(Debug, Error)]
pub enum SandboxError {
    #[error("Sandbox already exists: {0}")]
    AlreadyExists(String),
    #[error("Sandbox not found: {0}")]
    NotFound(String),
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Sandbox is not running: {0}")]
    NotRunning(String),
    #[error("Sandbox is already running: {0}")]
    AlreadyRunning(String),
}

// ---------------------------------------------------------------------------
// Sandbox Instance
// ---------------------------------------------------------------------------

struct SandboxInstance {
    config: SandboxConfig,
    state: SandboxState,
    audit: SandboxAudit,
    #[allow(dead_code)]
    child: Option<std::process::Child>,
}

// ---------------------------------------------------------------------------
// Sandbox Manager
// ---------------------------------------------------------------------------

pub struct SandboxManager {
    sandboxes: HashMap<String, SandboxInstance>,
}

impl SandboxManager {
    pub fn new() -> Self {
        Self {
            sandboxes: HashMap::new(),
        }
    }

    pub fn create(&mut self, config: SandboxConfig) -> Result<String, SandboxError> {
        let id = config.id.clone();
        if self.sandboxes.contains_key(&id) {
            return Err(SandboxError::AlreadyExists(id));
        }

        let root = if config.fs_view.root.is_empty() {
            sandbox_dir(&id)
        } else {
            PathBuf::from(&config.fs_view.root)
        };
        std::fs::create_dir_all(&root)?;

        // Setup allowed paths inside sandbox root
        for path in &config.fs_view.allowed_paths {
            let abs = root.join(path.trim_start_matches('/'));
            if let Some(parent) = abs.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if !abs.exists() {
                let _ = std::fs::create_dir_all(&abs);
            }
        }

        #[cfg(target_os = "linux")]
        {
            // Bind mount allowed paths from host into sandbox (best-effort)
            for path in &config.fs_view.allowed_paths {
                let src = PathBuf::from(path);
                if !src.exists() {
                    continue;
                }
                let dst = root.join(path.trim_start_matches('/'));
                let _ = setup_bind_mount(&src, &dst, config.fs_view.read_only);
            }

            // Bind mount essential system directories so basic binaries work inside chroot
            for sys_dir in ["/bin", "/lib", "/lib64", "/usr"] {
                let src = PathBuf::from(sys_dir);
                if src.exists() {
                    let dst = root.join(sys_dir.trim_start_matches('/'));
                    let _ = setup_bind_mount(&src, &dst, true);
                }
            }
        }

        let audit = SandboxAudit::new(&id);
        audit.log("sandbox.create", &config.name, "ok");

        let instance = SandboxInstance {
            config,
            state: SandboxState::Creating,
            audit,
            child: None,
        };

        self.sandboxes.insert(id.clone(), instance);
        Ok(id)
    }

    pub fn start(&mut self, id: &str) -> Result<u32, SandboxError> {
        let instance = self
            .sandboxes
            .get_mut(id)
            .ok_or_else(|| SandboxError::NotFound(id.to_string()))?;

        if matches!(instance.state, SandboxState::Running { .. }) {
            return Err(SandboxError::AlreadyRunning(id.to_string()));
        }

        let root = if instance.config.fs_view.root.is_empty() {
            sandbox_dir(id)
        } else {
            PathBuf::from(&instance.config.fs_view.root)
        };
        let agent = instance.config.agent.clone();

        // Placeholder: spawn a long-lived sleeper process so we have a real PID.
        // In production this will be replaced by the actual agent binary.
        let mut cmd = std::process::Command::new("sleep");
        cmd.arg("3600");
        cmd.current_dir(&root);

        #[cfg(target_os = "linux")]
        {
            let root_c = std::ffi::CString::new(root.to_string_lossy().as_bytes())
                .map_err(|_| SandboxError::InvalidConfig("sandbox root contains null byte".to_string()))?;
            let max_memory = instance.config.resource_limits.max_memory_mb;
            let max_cpu = instance.config.resource_limits.max_cpu_percent;

            use std::os::unix::process::CommandExt;
            unsafe {
                cmd.pre_exec(move || {
                    if libc::chroot(root_c.as_ptr()) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    libc::chdir(b"/\0".as_ptr() as *const _);

                    if let Some(mem_mb) = max_memory {
                        let lim = (mem_mb as u64) * 1024 * 1024;
                        let mut rlim: libc::rlimit = std::mem::zeroed();
                        rlim.rlim_cur = lim;
                        rlim.rlim_max = lim;
                        libc::setrlimit(libc::RLIMIT_AS, &rlim);
                    }

                    if let Some(cpu) = max_cpu {
                        let mut rlim: libc::rlimit = std::mem::zeroed();
                        rlim.rlim_cur = cpu as u64;
                        rlim.rlim_max = cpu as u64;
                        libc::setrlimit(libc::RLIMIT_CPU, &rlim);
                    }

                    apply_seccomp_filter();
                    Ok(())
                });
            }
        }

        #[cfg(not(target_os = "linux"))]
        {
            log::info!(
                "[sandbox] Non-Linux platform: using directory isolation + capability enforcement only"
            );
        }

        let child = cmd.spawn()?;
        let pid = child.id();

        instance.child = Some(child);
        instance.state = SandboxState::Running {
            started_at: now_secs(),
            pid,
        };
        instance.audit.log("sandbox.start", &agent, "ok");

        Ok(pid)
    }

    pub fn stop(&mut self, id: &str) -> Result<i32, SandboxError> {
        let instance = self
            .sandboxes
            .get_mut(id)
            .ok_or_else(|| SandboxError::NotFound(id.to_string()))?;

        let exit_code = if let Some(mut child) = instance.child.take() {
            let _ = child.kill();
            match child.wait() {
                Ok(status) => status.code().unwrap_or(-1),
                Err(_) => -1,
            }
        } else {
            -1
        };

        instance.state = SandboxState::Stopped { exit_code };
        instance
            .audit
            .log("sandbox.stop", "", &format!("exit={exit_code}"));
        Ok(exit_code)
    }

    pub fn status(&self, id: &str) -> Option<SandboxState> {
        self.sandboxes.get(id).map(|i| i.state.clone())
    }

    pub fn list(&self) -> Vec<(String, SandboxState)> {
        self.sandboxes
            .iter()
            .map(|(k, v)| (k.clone(), v.state.clone()))
            .collect()
    }

    pub fn audit(&self, id: &str, limit: usize) -> Result<Vec<AuditEntry>, SandboxError> {
        let instance = self
            .sandboxes
            .get(id)
            .ok_or_else(|| SandboxError::NotFound(id.to_string()))?;
        Ok(instance.audit.recent(limit))
    }

    pub fn log_action(&self, sandbox_id: &str, action: &str, target: &str, result: &str) {
        if let Some(instance) = self.sandboxes.get(sandbox_id) {
            instance.audit.log(action, target, result);
        }
    }

    pub fn check_expired(&mut self) -> Vec<String> {
        let now = now_secs();
        let mut expired = Vec::new();
        for (id, instance) in &mut self.sandboxes {
            if let SandboxState::Running { started_at, .. } = instance.state {
                if let Some(max_dur) = instance.config.resource_limits.max_duration_secs {
                    if now.saturating_sub(started_at) > max_dur as u64 {
                        expired.push(id.clone());
                    }
                }
            }
        }
        for id in &expired {
            if let Err(e) = self.stop(id) {
                log::warn!("[sandbox] Failed to stop expired sandbox {id}: {e}");
                if let Some(instance) = self.sandboxes.get_mut(id) {
                    instance.state = SandboxState::Stopped { exit_code: -1 };
                    instance.audit.log("sandbox.expired", "", "auto_terminated");
                }
            }
        }
        expired
    }

    // -----------------------------------------------------------------------
    // Capability filtering
    // -----------------------------------------------------------------------

    pub fn is_capability_allowed(
        &self,
        sandbox_id: &str,
        cap: &aura_caps::Capability,
    ) -> bool {
        let Some(instance) = self.sandboxes.get(sandbox_id) else {
            return false;
        };
        for val in &instance.config.capabilities {
            if let Ok(allowed) = serde_json::from_value::<aura_caps::Capability>(val.clone()) {
                if aura_caps::cap_matches(&allowed, cap) {
                    return true;
                }
            }
        }
        false
    }

    pub fn is_network_allowed(&self, sandbox_id: &str, domain: &str) -> bool {
        let Some(instance) = self.sandboxes.get(sandbox_id) else {
            return false;
        };
        let allowed = &instance.config.resource_limits.max_network_domains;
        if allowed.is_empty() {
            return false;
        }
        allowed.iter().any(|d| {
            d == "*"
                || d == domain
                || domain.ends_with(d.trim_start_matches('*').trim_start_matches('.'))
        })
    }

    pub fn is_path_allowed(&self, sandbox_id: &str, path: &str) -> bool {
        let Some(instance) = self.sandboxes.get(sandbox_id) else {
            return false;
        };
        // Hidden paths override allowed paths
        for hidden in &instance.config.fs_view.hidden_paths {
            if aura_caps::path_matches(hidden, path) {
                return false;
            }
        }
        // If no allowed paths specified, allow everything not hidden
        if instance.config.fs_view.allowed_paths.is_empty() {
            return true;
        }
        instance
            .config
            .fs_view
            .allowed_paths
            .iter()
            .any(|p| aura_caps::path_matches(p, path))
    }

    pub fn config(&self, sandbox_id: &str) -> Option<&SandboxConfig> {
        self.sandboxes.get(sandbox_id).map(|i| &i.config)
    }

    pub fn find_sandbox_for_agent(&self, agent: &str) -> Option<String> {
        self.sandboxes
            .iter()
            .find(|(_, i)| i.config.agent == agent)
            .map(|(id, _)| id.clone())
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn sandbox_dir(id: &str) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home)
        .join(".local/share/auraos/sandbox")
        .join(id)
}

#[cfg(target_os = "linux")]
fn setup_bind_mount(src: &std::path::Path, dst: &std::path::Path, read_only: bool) -> std::io::Result<()> {
    if !dst.exists() {
        if src.is_dir() {
            std::fs::create_dir_all(dst)?;
        } else {
            if let Some(parent) = dst.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(dst, "")?;
        }
    }
    let src_c = std::ffi::CString::new(src.to_string_lossy().as_bytes())
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid src path"))?;
    let dst_c = std::ffi::CString::new(dst.to_string_lossy().as_bytes())
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid dst path"))?;

    let rc = unsafe {
        libc::mount(
            src_c.as_ptr(),
            dst_c.as_ptr(),
            std::ptr::null(),
            libc::MS_BIND | libc::MS_REC,
            std::ptr::null(),
        )
    };
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }

    if read_only {
        let rc2 = unsafe {
            libc::mount(
                std::ptr::null(),
                dst_c.as_ptr(),
                std::ptr::null(),
                libc::MS_REMOUNT | libc::MS_BIND | libc::MS_RDONLY | libc::MS_REC,
                std::ptr::null(),
            )
        };
        if rc2 != 0 {
            log::warn!(
                "[sandbox] Failed to remount read-only {}: {}",
                dst.display(),
                std::io::Error::last_os_error()
            );
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
unsafe fn apply_seccomp_filter() {
    use std::mem;

    // BPF seccomp filter: allow common safe syscalls, deny dangerous ones.
    // Architecture check + syscall number comparisons.
    const SECCOMP_RET_ALLOW: u16 = 0x7fff;
    const SECCOMP_RET_KILL: u16 = 0x0000;
    const SECCOMP_RET_ERRNO: u16 = 0x0005_0000 | 1; // EPERM

    #[repr(C)]
    struct sock_filter {
        code: u16,
        jt: u8,
        jf: u8,
        k: u32,
    }

    #[repr(C)]
    struct sock_fprog {
        len: u16,
        filter: *const sock_filter,
    }

    const AUDIT_ARCH_X86_64: u32 = 0xc000_003e;

    // Syscall numbers (x86_64 Linux)
    const SYS_EXECVE: u32 = 59;
    const SYS_EXECVEAT: u32 = 322;
    const SYS_PTRACE: u32 = 101;
    const SYS_MOUNT: u32 = 165;
    const SYS_UMOUNT2: u32 = 166;
    const SYS_PIVOT_ROOT: u32 = 155;
    const SYS_CHROOT: u32 = 161;
    const SYS_SETUID: u32 = 105;
    const SYS_SETGID: u32 = 106;
    const SYS_SETREUID: u32 = 113;
    const SYS_SETREGID: u32 = 114;
    const SYS_SETRESUID: u32 = 117;
    const SYS_SETRESGID: u32 = 119;
    const SYS_CAPSET: u32 = 126;
    const SYS_REBOOT: u32 = 169;
    const SYS_INIT_MODULE: u32 = 175;
    const SYS_FINIT_MODULE: u32 = 313;
    const SYS_KEXEC_LOAD: u32 = 246;
    const SYS_OPEN_BY_HANDLE_AT: u32 = 304;

    // BPF load arch
    macro_rules! bpf_stmt {
        ($code:expr, $k:expr) => {
            sock_filter { code: $code, jt: 0, jf: 0, k: $k }
        };
    }
    macro_rules! bpf_jump {
        ($code:expr, $k:expr, $jt:expr, $jf:expr) => {
            sock_filter { code: $code, jt: $jt, jf: $jf, k: $k }
        };
    }

    let filter: [sock_filter; 38] = [
        // Load arch
        bpf_stmt!(0x20, 4), // ld arch
        bpf_jump!(0x15, AUDIT_ARCH_X86_64, 0, 36), // jeq x86_64, next, kill
        // Load syscall number
        bpf_stmt!(0x20, 0), // ld nr
        // Deny dangerous syscalls
        bpf_jump!(0x15, SYS_EXECVE, 34, 0),
        bpf_jump!(0x15, SYS_EXECVEAT, 33, 0),
        bpf_jump!(0x15, SYS_PTRACE, 32, 0),
        bpf_jump!(0x15, SYS_MOUNT, 31, 0),
        bpf_jump!(0x15, SYS_UMOUNT2, 30, 0),
        bpf_jump!(0x15, SYS_PIVOT_ROOT, 29, 0),
        bpf_jump!(0x15, SYS_CHROOT, 28, 0),
        bpf_jump!(0x15, SYS_SETUID, 27, 0),
        bpf_jump!(0x15, SYS_SETGID, 26, 0),
        bpf_jump!(0x15, SYS_SETREUID, 25, 0),
        bpf_jump!(0x15, SYS_SETREGID, 24, 0),
        bpf_jump!(0x15, SYS_SETRESUID, 23, 0),
        bpf_jump!(0x15, SYS_SETRESGID, 22, 0),
        bpf_jump!(0x15, SYS_CAPSET, 21, 0),
        bpf_jump!(0x15, SYS_REBOOT, 20, 0),
        bpf_jump!(0x15, SYS_INIT_MODULE, 19, 0),
        bpf_jump!(0x15, SYS_FINIT_MODULE, 18, 0),
        bpf_jump!(0x15, SYS_KEXEC_LOAD, 17, 0),
        bpf_jump!(0x15, SYS_OPEN_BY_HANDLE_AT, 16, 0),
        // Allow everything else
        bpf_stmt!(0x06, SECCOMP_RET_ALLOW as u32),
        // Deny path: return EPERM
        bpf_stmt!(0x06, SECCOMP_RET_ERRNO),
    ];

    let prog = sock_fprog {
        len: filter.len() as u16,
        filter: filter.as_ptr(),
    };

    // Requires NO_NEW_PRIVS before seccomp filter
    let rc = libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0);
    if rc != 0 {
        log::warn!("[sandbox] prctl(NO_NEW_PRIVS) failed: {}", std::io::Error::last_os_error());
        return;
    }

    let rc2 = libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &prog as *const _ as usize, 0, 0);
    if rc2 != 0 {
        log::warn!("[sandbox] seccomp filter load failed: {}", std::io::Error::last_os_error());
    } else {
        log::info!("[sandbox] seccomp-bpf filter active — {} dangerous syscalls blocked", 19);
    }
}

#[cfg(not(target_os = "linux"))]
#[allow(dead_code)]
unsafe fn apply_seccomp_filter() {
    log::debug!("[sandbox] seccomp not available on this platform");
}
