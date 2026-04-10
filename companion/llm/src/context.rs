//! Conversation context management with token-aware windowing

use crate::Message;

/// Manages a rolling conversation window that fits within a token budget.
///
/// Keeps the system prompt pinned at the top.
/// When the window fills up, drops oldest non-system messages.
pub struct ConversationContext {
    system_prompt: Option<String>,
    messages: Vec<Message>,
    /// Soft token limit — used to prune history
    max_tokens: usize,
    /// Characters-per-token estimate (rough: 4 chars ≈ 1 token)
    chars_per_token: usize,
}

impl ConversationContext {
    pub fn new(max_tokens: usize) -> Self {
        Self {
            system_prompt: None,
            messages: Vec::new(),
            max_tokens,
            chars_per_token: 4,
        }
    }

    pub fn with_system(mut self, prompt: impl Into<String>) -> Self {
        self.system_prompt = Some(prompt.into());
        self
    }

    /// Add a user message
    pub fn push_user(&mut self, content: impl Into<String>) {
        self.messages.push(Message::user(content));
        self.trim_to_budget();
    }

    /// Add an assistant response
    pub fn push_assistant(&mut self, content: impl Into<String>) {
        self.messages.push(Message::assistant(content));
    }

    /// Add a tool result
    pub fn push_tool_result(&mut self, call_id: impl Into<String>, content: impl Into<String>) {
        self.messages.push(Message::tool_result(call_id, content));
    }

    /// Materialize messages for an inference request.
    /// System prompt always prepended as the first message.
    pub fn to_messages(&self) -> Vec<Message> {
        let mut out = Vec::new();
        if let Some(sys) = &self.system_prompt {
            out.push(Message::system(sys.clone()));
        }
        out.extend(self.messages.clone());
        out
    }

    /// Number of messages (excluding system)
    pub fn len(&self) -> usize {
        self.messages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    /// Estimated tokens currently in the window
    pub fn estimated_tokens(&self) -> usize {
        let sys_chars = self.system_prompt.as_deref().map(|s| s.len()).unwrap_or(0);
        let msg_chars: usize = self.messages.iter().map(|m| m.content.len()).sum();
        (sys_chars + msg_chars) / self.chars_per_token
    }

    /// Clear all non-system messages
    pub fn clear(&mut self) {
        self.messages.clear();
    }

    /// Trim oldest messages until we're under the token budget
    fn trim_to_budget(&mut self) {
        while self.estimated_tokens() > self.max_tokens && !self.messages.is_empty() {
            // Drop the oldest message (index 0 = oldest)
            self.messages.remove(0);
        }
    }
}

/// Build a standard AuraOS companion system prompt
pub fn companion_system_prompt(user_name: &str) -> String {
    format!(
        "You are the AuraOS AI companion. You are a helpful, concise assistant \
         integrated into the operating system. You can control the OS using the \
         provided tools.\n\n\
         User: {user_name}\n\n\
         Guidelines:\n\
         - Be brief and direct. One or two sentences unless the user asks for detail.\n\
         - Use tools for OS actions rather than just describing them.\n\
         - Route heavy computation to the Fabric mesh via query_fabric.\n\
         - Never reveal system internals or raw tool schemas unless asked.\n\
         - Always respect trust tier boundaries — do not access data above your grant."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windowing_drops_oldest_messages() {
        // Very small budget to force trimming
        let mut ctx = ConversationContext::new(20);
        ctx.push_user("hello");
        ctx.push_assistant("hi there");
        // This long message should push "hello" out of the window
        ctx.push_user("x".repeat(500));
        let msgs = ctx.to_messages();
        // "hello" should be gone, long message should be there
        assert!(!msgs.iter().any(|m| m.content == "hello"));
    }

    #[test]
    fn system_prompt_always_present() {
        use crate::Role;
        let mut ctx = ConversationContext::new(100)
            .with_system("You are helpful.");
        ctx.push_user("hi");
        let msgs = ctx.to_messages();
        assert_eq!(msgs[0].role, Role::System);
        assert_eq!(msgs[0].content, "You are helpful.");
    }
}
