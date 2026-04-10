//! AuraOS Files App
//!
//! A DEFS-native file browser. Shows particles, not raw files.
//! Particles are the semantic storage units in AuraOS — they have
//! AI tags, content hashes, relationships, and trust zones.
//!
//! Views: Grid (visual preview), List (metadata), Timeline (by date), Semantic (by meaning)

pub mod browser;
pub mod search;
pub mod particle_view;

pub use browser::{FileBrowser, BrowserState, ViewMode, SortOrder};
pub use search::SearchQuery;
pub use particle_view::ParticleView;
