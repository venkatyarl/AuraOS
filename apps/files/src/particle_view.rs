//! Particle view — renders a single DEFS particle in the browser

/// A particle as seen by the files app
#[derive(Debug, Clone)]
pub struct ParticleView {
    pub id: String,
    pub name: String,
    pub kind: ParticleDisplayKind,
    pub size_bytes: u64,
    pub created_at: u64,
    pub modified_at: u64,
    pub tags: Vec<String>,
    pub trust_zone: String,
    /// Preview data (thumbnail bytes) if available
    pub preview: Option<Vec<u8>>,
    /// Where this particle lives (local DEFS, or hub node name)
    pub location: ParticleLocation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleDisplayKind {
    Document,
    Image,
    Audio,
    Video,
    Code,
    Data,
    Archive,
    Directory,
    Unknown,
}

impl ParticleDisplayKind {
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "pdf" | "doc" | "docx" | "txt" | "md" | "rtf" => Self::Document,
            "jpg" | "jpeg" | "png" | "gif" | "webp" | "svg" | "heic" => Self::Image,
            "mp3" | "flac" | "wav" | "aac" | "ogg" | "m4a" => Self::Audio,
            "mp4" | "mkv" | "mov" | "avi" | "webm" => Self::Video,
            "rs" | "py" | "js" | "ts" | "go" | "c" | "cpp" | "java" => Self::Code,
            "csv" | "json" | "xml" | "sqlite" | "parquet" => Self::Data,
            "zip" | "tar" | "gz" | "bz2" | "xz" | "7z" => Self::Archive,
            _ => Self::Unknown,
        }
    }

    pub fn icon_name(&self) -> &'static str {
        match self {
            Self::Document => "document-text",
            Self::Image => "photo",
            Self::Audio => "musical-note",
            Self::Video => "film",
            Self::Code => "code-bracket",
            Self::Data => "table-cells",
            Self::Archive => "archive-box",
            Self::Directory => "folder",
            Self::Unknown => "document",
        }
    }
}

#[derive(Debug, Clone)]
pub enum ParticleLocation {
    LocalDefs,
    HubNode { hub_name: String, hub_ip: String },
    Synced { local: bool, hub_name: String },
}

impl ParticleView {
    pub fn is_remote(&self) -> bool {
        matches!(self.location, ParticleLocation::HubNode { .. })
    }

    pub fn display_size(&self) -> String {
        let bytes = self.size_bytes;
        if bytes < 1024 {
            format!("{bytes} B")
        } else if bytes < 1024 * 1024 {
            format!("{:.1} KB", bytes as f64 / 1024.0)
        } else if bytes < 1024 * 1024 * 1024 {
            format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
        } else {
            format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_from_extension() {
        assert_eq!(
            ParticleDisplayKind::from_extension("png"),
            ParticleDisplayKind::Image
        );
        assert_eq!(
            ParticleDisplayKind::from_extension("RS"),
            ParticleDisplayKind::Code
        );
        assert_eq!(
            ParticleDisplayKind::from_extension("xyz"),
            ParticleDisplayKind::Unknown
        );
    }

    #[test]
    fn display_size() {
        let p = ParticleView {
            id: "x".into(),
            name: "test".into(),
            kind: ParticleDisplayKind::Document,
            size_bytes: 1_536_000,
            created_at: 0,
            modified_at: 0,
            tags: vec![],
            trust_zone: "personal".into(),
            preview: None,
            location: ParticleLocation::LocalDefs,
        };
        assert_eq!(p.display_size(), "1.5 MB");
    }
}
