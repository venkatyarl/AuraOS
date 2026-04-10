//! FUSE filesystem implementation for AuraOS Phase 1 (Ubuntu)
//!
//! Mounts DEFS at /aurafs using FUSE so Ubuntu treats it as a normal filesystem.
//! Every file the user or OS creates in /aurafs is stored as a DEFS Particle.
//!
//! Phase 4: this entire module is removed and DEFS is in the AuraOS kernel directly.

use fuser::{
    FileAttr, FileType, Filesystem, ReplyAttr, ReplyData, ReplyDirectory, ReplyEntry,
    ReplyWrite, Request,
};
use libc::ENOENT;
use std::ffi::OsStr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use crate::store::ParticleStore;
use crate::particle::{Particle, ParticleKind, TrustZone};

const TTL: Duration = Duration::from_secs(1);
const ROOT_INO: u64 = 1;

/// FUSE filesystem backed by the DEFS Particle store
pub struct DefsFs {
    store: Arc<Mutex<ParticleStore>>,
    /// Maps FUSE inode numbers to particle IDs
    ino_to_id: std::collections::HashMap<u64, String>,
    /// Maps particle IDs to FUSE inode numbers
    id_to_ino: std::collections::HashMap<String, u64>,
    next_ino: u64,
}

impl DefsFs {
    pub fn new(store: Arc<Mutex<ParticleStore>>) -> Self {
        let mut fs = Self {
            store,
            ino_to_id: std::collections::HashMap::new(),
            id_to_ino: std::collections::HashMap::new(),
            next_ino: 2, // 1 is root
        };
        fs.ino_to_id.insert(ROOT_INO, "root".to_string());
        fs.id_to_ino.insert("root".to_string(), ROOT_INO);
        fs
    }

    fn alloc_ino(&mut self, particle_id: &str) -> u64 {
        if let Some(&ino) = self.id_to_ino.get(particle_id) {
            return ino;
        }
        let ino = self.next_ino;
        self.next_ino += 1;
        self.ino_to_id.insert(ino, particle_id.to_string());
        self.id_to_ino.insert(particle_id.to_string(), ino);
        ino
    }

    fn particle_to_attr(&mut self, p: &Particle, ino: u64) -> FileAttr {
        let kind = match &p.kind {
            ParticleKind::Collection => FileType::Directory,
            _ => FileType::RegularFile,
        };

        FileAttr {
            ino,
            size: p.size,
            blocks: (p.size + 511) / 512,
            atime: UNIX_EPOCH + Duration::from_secs(p.accessed_at),
            mtime: UNIX_EPOCH + Duration::from_secs(p.modified_at),
            ctime: UNIX_EPOCH + Duration::from_secs(p.modified_at),
            crtime: UNIX_EPOCH + Duration::from_secs(p.created_at),
            kind,
            perm: if kind == FileType::Directory { 0o755 } else { 0o644 },
            nlink: 1,
            uid: 1000,
            gid: 1000,
            rdev: 0,
            flags: 0,
            blksize: 512,
        }
    }
}

impl Filesystem for DefsFs {
    fn lookup(&mut self, _req: &Request, parent: u64, name: &OsStr, reply: ReplyEntry) {
        let name_str = name.to_string_lossy().to_string();
        let store = self.store.lock().unwrap();

        let parent_id = self.ino_to_id.get(&parent).cloned();
        let children = store.children(parent_id.as_deref());

        if let Some(child) = children.into_iter().find(|p| p.name == name_str) {
            let child_id = child.id.clone();
            let child_clone = child.clone();
            drop(store);

            let ino = self.alloc_ino(&child_id);
            let attr = self.particle_to_attr(&child_clone, ino);
            reply.entry(&TTL, &attr, 0);
        } else {
            reply.error(ENOENT);
        }
    }

    fn getattr(&mut self, _req: &Request, ino: u64, _fh: Option<u64>, reply: ReplyAttr) {
        let particle_id = match self.ino_to_id.get(&ino) {
            Some(id) => id.clone(),
            None => { reply.error(ENOENT); return; }
        };

        let store = self.store.lock().unwrap();
        if let Some(p) = store.get(&particle_id) {
            let p_clone = p.clone();
            drop(store);
            let attr = self.particle_to_attr(&p_clone, ino);
            reply.attr(&TTL, &attr);
        } else {
            reply.error(ENOENT);
        }
    }

    fn read(
        &mut self,
        _req: &Request,
        ino: u64,
        _fh: u64,
        offset: i64,
        size: u32,
        _flags: i32,
        _lock: Option<u64>,
        reply: ReplyData,
    ) {
        let particle_id = match self.ino_to_id.get(&ino) {
            Some(id) => id.clone(),
            None => { reply.error(ENOENT); return; }
        };

        let store = self.store.lock().unwrap();
        if let Some(p) = store.get(&particle_id) {
            let start = offset as usize;
            let end = (start + size as usize).min(p.content.len());
            if start <= p.content.len() {
                reply.data(&p.content[start..end]);
            } else {
                reply.data(&[]);
            }
        } else {
            reply.error(ENOENT);
        }
    }

    fn write(
        &mut self,
        _req: &Request,
        ino: u64,
        _fh: u64,
        offset: i64,
        data: &[u8],
        _write_flags: u32,
        _flags: i32,
        _lock_owner: Option<u64>,
        reply: ReplyWrite,
    ) {
        let particle_id = match self.ino_to_id.get(&ino) {
            Some(id) => id.clone(),
            None => { reply.error(ENOENT); return; }
        };

        let mut store = self.store.lock().unwrap();
        if let Some(p) = store.get_mut(&particle_id) {
            let offset = offset as usize;
            if offset + data.len() > p.content.len() {
                p.content.resize(offset + data.len(), 0);
            }
            p.content[offset..offset + data.len()].copy_from_slice(data);
            let new_content = p.content.clone();
            p.update_content(new_content);
            reply.written(data.len() as u32);
        } else {
            reply.error(ENOENT);
        }
    }

    fn readdir(
        &mut self,
        _req: &Request,
        ino: u64,
        _fh: u64,
        offset: i64,
        mut reply: ReplyDirectory,
    ) {
        let parent_id = match self.ino_to_id.get(&ino) {
            Some(id) => id.clone(),
            None => { reply.error(ENOENT); return; }
        };

        let store = self.store.lock().unwrap();
        let children: Vec<_> = store.children(Some(&parent_id))
            .into_iter()
            .map(|p| (p.id.clone(), p.name.clone(), p.kind.clone()))
            .collect();
        drop(store);

        let mut entries = vec![
            (ino, FileType::Directory, ".".to_string()),
            (ino, FileType::Directory, "..".to_string()),
        ];

        for (id, name, kind) in children {
            let child_ino = self.alloc_ino(&id);
            let fuse_kind = match kind {
                ParticleKind::Collection => FileType::Directory,
                _ => FileType::RegularFile,
            };
            entries.push((child_ino, fuse_kind, name));
        }

        for (i, (child_ino, kind, name)) in entries.into_iter().enumerate().skip(offset as usize) {
            if reply.add(child_ino, (i + 1) as i64, kind, &name) {
                break;
            }
        }
        reply.ok();
    }

    fn mkdir(
        &mut self,
        _req: &Request,
        parent: u64,
        name: &OsStr,
        _mode: u32,
        _umask: u32,
        reply: ReplyEntry,
    ) {
        let name_str = name.to_string_lossy().to_string();
        let parent_id = match self.ino_to_id.get(&parent) {
            Some(id) => id.clone(),
            None => { reply.error(ENOENT); return; }
        };

        let mut store = self.store.lock().unwrap();
        let mut col = Particle::new_collection(&name_str, "aura");
        col.parent_id = Some(parent_id);
        let id = col.id.clone();
        let col_clone = col.clone();
        store.insert(col).ok();
        drop(store);

        let ino = self.alloc_ino(&id);
        let attr = self.particle_to_attr(&col_clone, ino);
        reply.entry(&TTL, &attr, 0);
    }
}
