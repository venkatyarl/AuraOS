//! Search query model for the files app

/// A parsed search query
#[derive(Debug, Clone, Default)]
pub struct SearchQuery {
    /// Raw text from the search box
    pub text: String,
    /// Filter by file type
    pub kind_filter: Option<KindFilter>,
    /// Filter by tag (DEFS semantic tags)
    pub tag_filter: Option<String>,
    /// Filter by date range
    pub date_range: Option<DateRange>,
    /// Trust zone filter
    pub trust_zone: Option<String>,
    /// Include results from the Fabric (hub nodes)
    pub include_fabric: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KindFilter {
    Images,
    Documents,
    Code,
    Audio,
    Video,
    Data,
}

#[derive(Debug, Clone, Copy)]
pub struct DateRange {
    pub from_secs: u64,
    pub to_secs: u64,
}

impl SearchQuery {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Default::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
            && self.kind_filter.is_none()
            && self.tag_filter.is_none()
            && self.date_range.is_none()
    }

    /// Parse special prefixes like "tag:work", "type:image", "zone:personal"
    pub fn parse(raw: &str) -> Self {
        let mut q = Self::new(raw);
        let mut words = Vec::new();

        for token in raw.split_whitespace() {
            if let Some(tag) = token.strip_prefix("tag:") {
                q.tag_filter = Some(tag.to_string());
            } else if let Some(kind) = token.strip_prefix("type:") {
                q.kind_filter = match kind {
                    "image" | "photo" => Some(KindFilter::Images),
                    "doc" | "document" | "pdf" => Some(KindFilter::Documents),
                    "code" | "source" => Some(KindFilter::Code),
                    "audio" | "music" => Some(KindFilter::Audio),
                    "video" => Some(KindFilter::Video),
                    "data" | "csv" | "json" => Some(KindFilter::Data),
                    _ => None,
                };
            } else if let Some(zone) = token.strip_prefix("zone:") {
                q.trust_zone = Some(zone.to_string());
            } else {
                words.push(token);
            }
        }

        q.text = words.join(" ");
        q
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_with_type_filter() {
        let q = SearchQuery::parse("vacation photos type:image tag:2024");
        assert_eq!(q.text, "vacation photos");
        assert_eq!(q.kind_filter, Some(KindFilter::Images));
        assert_eq!(q.tag_filter.as_deref(), Some("2024"));
    }

    #[test]
    fn empty_query() {
        assert!(SearchQuery::default().is_empty());
    }
}
