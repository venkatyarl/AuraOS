//! AuraOS Files App
//!
//! A DEFS-native file browser. Shows particles, not raw files.
//! Particles are the semantic storage units in AuraOS — they have
//! AI tags, content hashes, relationships, and trust zones.
//!
//! Views: Grid (visual preview), List (metadata), Timeline (by date), Semantic (by meaning)

pub mod browser;
pub mod particle_view;
pub mod search;

pub use browser::{BrowserEntry, BrowserState, FileBrowser, SortOrder, ViewMode};
pub use particle_view::ParticleView;
pub use search::SearchQuery;
