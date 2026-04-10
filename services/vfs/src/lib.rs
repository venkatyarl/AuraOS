use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write, Seek, SeekFrom};
use serde::{Serialize, Deserialize};
use thiserror::Error;
use dashmap::DashMap;
use crossbeam_channel::{Sender, Receiver, unbounded};

#[derive(Error, Debug)]
pub enum VfsError {
    #[error("Path not found: {0}")]
    NotFound(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid mount point: {0}")]
    InvalidMount(String),
    #[error("Operation not supported: {0}")]
    NotSupported(String),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MountPoint {
    Defs(String),       // Path to DEFS root on host
    TmpFs,              // In-memory tmpfs
    ProcFs,             // Process information
    HostLinux(String),  // Direct mapping to host path
}

#[derive(Clone, Debug)]
pub enum VfsEvent {
    Created(PathBuf),
    Modified(PathBuf),
    Deleted(PathBuf),
}

pub struct VfsService {
    mounts: DashMap<PathBuf, MountPoint>,
    open_files: DashMap<u64, Arc<dyn VfsNode>>,
    next_fd: std::sync::atomic::AtomicU64,
    watchers: DashMap<PathBuf, Vec<Sender<VfsEvent>>>,
}

trait VfsNode: Send + Sync {
    fn read(&self, offset: u64, buf: &mut [u8]) -> Result<usize, VfsError>;
    fn write(&self, offset: u64, buf: &[u8]) -> Result<usize, VfsError>;
    fn close(&self) -> Result<(), VfsError>;
}

struct HostFile {
    file: RwLock<File>,
}

impl VfsNode for HostFile {
    fn read(&self, offset: u64, buf: &mut [u8]) -> Result<usize, VfsError> {
        let mut file = self.file.write().map_err(|_| VfsError::NotSupported("Lock poisoned".into()))?;
        file.seek(SeekFrom::Start(offset))?;
        let bytes_read = file.read(buf)?;
        Ok(bytes_read)
    }

    fn write(&self, offset: u64, buf: &[u8]) -> Result<usize, VfsError> {
        let mut file = self.file.write().map_err(|_| VfsError::NotSupported("Lock poisoned".into()))?;
        file.seek(SeekFrom::Start(offset))?;
        let bytes_written = file.write(buf)?;
        Ok(bytes_written)
    }

    fn close(&self) -> Result<(), VfsError> {
        Ok(())
    }
}

impl VfsService {
    pub fn new() -> Self {
        let service = Self {
            mounts: DashMap::new(),
            open_files: DashMap::new(),
            next_fd: std::sync::atomic::AtomicU64::new(1),
            watchers: DashMap::new(),
        };
        
        // Default mount points
        service.mount("/aurafs", MountPoint::Defs("/var/lib/auraos/defs".to_string()));
        service.mount("/tmp", MountPoint::TmpFs);
        service.mount("/proc", MountPoint::ProcFs);
        
        service
    }

    pub fn mount(&self, path: &str, mount_point: MountPoint) {
        self.mounts.insert(PathBuf::from(path), mount_point);
    }

    pub fn resolve_path(&self, path: &str) -> Result<(MountPoint, PathBuf), VfsError> {
        let path_buf = PathBuf::from(path);
        let mut longest_match: Option<(PathBuf, MountPoint)> = None;

        for entry in self.mounts.iter() {
            let mount_path = entry.key();
            let mount_type = entry.value();
            if path_buf.starts_with(mount_path) {
                if longest_match.is_none() || mount_path.components().count() > longest_match.as_ref().unwrap().0.components().count() {
                    longest_match = Some((mount_path.clone(), mount_type.clone()));
                }
            }
        }

        if let Some((mount_path, mount_type)) = longest_match {
            let relative_path = path_buf.strip_prefix(&mount_path)
                .map_err(|_| VfsError::NotFound(path.to_string()))?;
            Ok((mount_type, relative_path.to_path_buf()))
        } else {
            Err(VfsError::NotFound(path.to_string()))
        }
    }

    pub fn open(&self, path: &str, options: std::fs::OpenOptions) -> Result<u64, VfsError> {
        let (mount_type, relative_path) = self.resolve_path(path)?;
        
        match mount_type {
            MountPoint::Defs(root) | MountPoint::HostLinux(root) => {
                let full_path = Path::new(&root).join(relative_path);
                let file = options.open(&full_path)?;
                let node = Arc::new(HostFile { file: RwLock::new(file) });
                let fd = self.next_fd.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                self.open_files.insert(fd, node);
                Ok(fd)
            }
            MountPoint::TmpFs => {
                // Simplified TmpFs implementation using host /tmp for now
                let full_path = Path::new("/tmp/auraos").join(relative_path);
                let file = options.open(&full_path)?;
                let node = Arc::new(HostFile { file: RwLock::new(file) });
                let fd = self.next_fd.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                self.open_files.insert(fd, node);
                Ok(fd)
            }
            MountPoint::ProcFs => {
                Err(VfsError::NotSupported("ProcFs not fully implemented".into()))
            }
        }
    }

    pub fn read(&self, fd: u64, buf: &mut [u8], offset: u64) -> Result<usize, VfsError> {
        let node = self.open_files.get(&fd)
            .ok_or_else(|| VfsError::NotFound(format!("fd {}", fd)))?;
        node.read(offset, buf)
    }

    pub fn write(&self, fd: u64, buf: &[u8], offset: u64) -> Result<usize, VfsError> {
        let node = self.open_files.get(&fd)
            .ok_or_else(|| VfsError::NotFound(format!("fd {}", fd)))?;
        node.write(offset, buf)
    }

    pub fn close(&self, fd: u64) -> Result<(), VfsError> {
        if let Some((_, node)) = self.open_files.remove(&fd) {
            node.close()?;
            Ok(())
        } else {
            Err(VfsError::NotFound(format!("fd {}", fd)))
        }
    }

    pub fn watch(&self, path: &str) -> Result<Receiver<VfsEvent>, VfsError> {
        let (tx, rx) = unbounded();
        let path_buf = PathBuf::from(path);
        self.watchers.entry(path_buf).or_insert_with(Vec::new).push(tx);
        Ok(rx)
    }

    pub fn notify(&self, event: VfsEvent) {
        let path = match &event {
            VfsEvent::Created(p) => p,
            VfsEvent::Modified(p) => p,
            VfsEvent::Deleted(p) => p,
        };

        if let Some(mut watchers) = self.watchers.get_mut(path) {
            watchers.retain(|tx| tx.send(event.clone()).is_ok());
        }
    }
}
