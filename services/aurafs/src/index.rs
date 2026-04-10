//! Semantic index for DEFS particle search
//!
//! Provides fast search across particles by content, tags, relationships,
//! and semantic similarity. Phase 1: simple text matching.
//! Phase 4: vector embeddings via AuraOS AI layer.

use std::collections::HashMap;
use crate::particle::Particle;

/// A search result with relevance score
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub particle_id: String,
    pub name: String,
    pub score: f32,
    pub match_reason: MatchReason,
}

#[derive(Debug, Clone)]
pub enum MatchReason {
    NameMatch,
    TagMatch { key: String, value: String },
    ContentMatch { snippet: String },
    SemanticMatch { similarity: f32 },
}

/// Semantic search index
pub struct SemanticIndex {
    /// name → particle IDs
    name_index: HashMap<String, Vec<String>>,
}

impl SemanticIndex {
    pub fn new() -> Self {
        Self { name_index: HashMap::new() }
    }

    /// Index a particle
    pub fn index(&mut self, particle: &Particle) {
        let words: Vec<String> = particle.name
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(|w| w.to_lowercase())
            .collect();

        for word in words {
            self.name_index
                .entry(word)
                .or_default()
                .push(particle.id.clone());
        }
    }

    /// Search by query string — returns matching particle IDs with scores
    pub fn search(&self, query: &str) -> Vec<(String, f32)> {
        let words: Vec<String> = query
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(|w| w.to_lowercase())
            .collect();

        let mut scores: HashMap<String, f32> = HashMap::new();

        for word in &words {
            if let Some(ids) = self.name_index.get(word) {
                for id in ids {
                    *scores.entry(id.clone()).or_insert(0.0) += 1.0;
                }
            }
        }

        let total_words = words.len() as f32;
        let mut results: Vec<(String, f32)> = scores
            .into_iter()
            .map(|(id, score)| (id, score / total_words))
            .collect();

        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        results
    }
}

impl Default for SemanticIndex {
    fn default() -> Self { Self::new() }
}
