use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum MemoryType {
    Episodic,
    Semantic,
    Procedural,
    Working,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: Uuid,
    pub content: String,
    pub timestamp: u64,
    pub importance: f32,
    pub tags: Vec<String>,
    pub context: String,
    pub memory_type: MemoryType,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MemoryStore {
    memories: HashMap<Uuid, MemoryEntry>,
    working_memory_window: VecDeque<Uuid>,
    window_size: usize,
}

impl MemoryStore {
    pub fn new(window_size: usize) -> Self {
        Self {
            memories: HashMap::new(),
            working_memory_window: VecDeque::with_capacity(window_size),
            window_size,
        }
    }

    /// Adds a new memory to the store.
    /// Importance is automatically scored based on length and tags (simplified for this implementation).
    pub fn add_memory(&mut self, content: String, memory_type: MemoryType, tags: Vec<String>, context: String) -> Uuid {
        let id = Uuid::new_v4();
        
        // Simple auto-scoring logic:
        // Base importance is 0.5. 
        // Increase based on content length (up to 0.2) and number of tags (up to 0.3).
        let length_score = (content.len() as f32 / 1000.0).min(0.2);
        let tag_score = (tags.len() as f32 * 0.1).min(0.3);
        let importance = 0.5 + length_score + tag_score;

        let entry = MemoryEntry {
            id,
            content,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            importance,
            tags,
            context,
            memory_type: memory_type.clone(),
        };

        self.memories.insert(id, entry);

        if memory_type == MemoryType::Working {
            self.update_working_memory(id);
        }

        id
    }

    fn update_working_memory(&mut self, id: Uuid) {
        if self.working_memory_window.len() >= self.window_size {
            self.working_memory_window.pop_front();
        }
        self.working_memory_window.push_back(id);
    }

    /// Recalls memories based on a search query (fuzzy search on content and tags).
    pub fn recall(&self, query: &str) -> Vec<MemoryEntry> {
        let query_lower = query.to_lowercase();
        let mut results: Vec<&MemoryEntry> = self.memories.values()
            .filter(|m| {
                m.content.to_lowercase().contains(&query_lower) || 
                m.tags.iter().any(|t| t.to_lowercase().contains(&query_lower))
            })
            .collect();

        // Sort by importance (descending)
        results.sort_by(|a, b| b.importance.partial_cmp(&a.importance).unwrap_or(std::cmp::Ordering::Equal));

        results.into_iter().cloned().collect()
    }

    /// Removes a memory by its ID.
    pub fn forget(&mut self, id: Uuid) {
        self.memories.remove(&id);
        self.working_memory_window.retain(|&x| x != id);
    }

    /// Returns the current working memory context (last N exchanges).
    pub fn get_working_memory(&self) -> Vec<MemoryEntry> {
        self.working_memory_window
            .iter()
            .filter_map(|id| self.memories.get(id).cloned())
            .collect()
    }

    /// Compresses old memories into a summary.
    /// In a real AI system, this would call an LLM. Here, we simulate it by 
    /// merging low-importance episodic memories into a single semantic summary.
    pub fn summarize_session(&mut self) {
        let to_summarize: Vec<Uuid> = self.memories.values()
            .filter(|m| m.memory_type == MemoryType::Episodic && m.importance < 0.6)
            .map(|m| m.id)
            .collect();

        if to_summarize.is_empty() {
            return;
        }

        let mut summary_content = String::from("Summary of previous session: ");
        for id in &to_summarize {
            if let Some(m) = self.memories.get(id) {
                summary_content.push_str(&format!("[{}] ", m.content));
            }
        }

        // Add the summary as a semantic memory
        self.add_memory(
            summary_content,
            MemoryType::Semantic,
            vec!["summary".to_string(), "compressed".to_string()],
            "Session summarization".to_string(),
        );

        // Remove the summarized episodic memories
        for id in to_summarize {
            self.forget(id);
        }
    }

    /// Persists the memory store to a JSON file.
    pub fn persist<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        let mut file = File::create(path)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

    /// Loads the memory store from a JSON file.
    pub fn load<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let mut file = File::open(path)?;
        let mut content = String::new();
        file.read_to_string(&mut content)?;
        let store: MemoryStore = serde_json::from_str(&content).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        Ok(store)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_recall() {
        let mut store = MemoryStore::new(5);
        store.add_memory(
            "The user likes coffee".to_string(),
            MemoryType::Semantic,
            vec!["preference".to_string(), "drink".to_string()],
            "User profile".to_string(),
        );
        
        let results = store.recall("coffee");
        assert_eq!(results.len(), 1);
        assert!(results[0].content.contains("coffee"));
    }

    #[test]
    fn test_working_memory() {
        let mut store = MemoryStore::new(2);
        store.add_memory("Msg 1".to_string(), MemoryType::Working, vec![], "".to_string());
        store.add_memory("Msg 2".to_string(), MemoryType::Working, vec![], "".to_string());
        store.add_memory("Msg 3".to_string(), MemoryType::Working, vec![], "".to_string());
        
        let wm = store.get_working_memory();
        assert_eq!(wm.len(), 2);
        assert_eq!(wm[0].content, "Msg 2");
        assert_eq!(wm[1].content, "Msg 3");
    }

    #[test]
    fn test_persistence() {
        let mut store = MemoryStore::new(5);
        store.add_memory("Persistent memory".to_string(), MemoryType::Semantic, vec![], "".to_string());
        
        let path = "test_memory.json";
        store.persist(path).unwrap();
        
        let loaded_store = MemoryStore::load(path).unwrap();
        assert_eq!(loaded_store.memories.len(), 1);
        
        std::fs::remove_file(path).unwrap();
    }
}
