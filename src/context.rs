use crate::{
    message::{Message, ToolCall},
    tools::ToolResult,
};

const RECENTS_TO_KEEP: usize = 10;
pub struct Context {
    history: Vec<Message>,
    system_prompt: String,
    token_count: u32,
    token_threshold: u32,
}

impl Context {
    pub fn new(system_prompt: &str, context_size: u32) -> Self {
        let system_prompt = system_prompt.to_string();
        Context {
            history: vec![Message::System {
                content: system_prompt.clone(),
            }],
            system_prompt,
            token_count: 0,
            token_threshold: context_size * 4 / 5, // 80%
        }
    }

    pub fn len(&self) -> usize {
        self.history.len()
    }
    pub fn truncate(&mut self, size: usize) {
        self.history.truncate(size);
    }

    pub fn messages(&self) -> &[Message] {
        &self.history
    }

    pub fn push_system(&mut self) {
        self.history.push(Message::System {
            content: self.system_prompt.clone(),
        });
    }

    pub fn push_user(&mut self, prompt: &str) {
        self.history.push(Message::User {
            content: prompt.to_string(),
        });
    }

    pub fn push_assistant(&mut self, content: String, tool_calls: Vec<ToolCall>) {
        self.history.push(Message::Assistant {
            content,
            tool_calls,
        });
    }

    pub fn push_tool(&mut self, tool_result: ToolResult) {
        self.history.push(Message::Tool {
            tool_call_id: tool_result.id,
            content: tool_result.content,
        });
    }

    pub fn update_tokens(&mut self, total_tokens: Option<u32>) {
        match total_tokens {
            Some(total_tokens) => self.token_count = total_tokens,
            None => {
                let tc: usize = self
                    .history
                    .iter()
                    .map(|m: &Message| m.content().len())
                    .sum();
                self.token_count = (tc / 4) as u32;
            }
        }
    }

    pub fn prune_tool_outputs(&mut self) {
        if self.token_count <= self.token_threshold {
            return;
        }
        let end = self.history.len().saturating_sub(RECENTS_TO_KEEP);

        for msg in &mut self.history[..end] {
            if let Message::Tool { content, .. } = msg {
                *content = String::from(
                    "[output removed to free up context: call the tool again if needed]",
                );
            }
        }
    }

    pub fn reset(&mut self, summary: &str) {
        self.history.clear();
        self.push_system();
        self.push_user(summary);
        let estimated = summary.len() as u32 / 4;
        self.update_tokens(Some(estimated));
    }

    pub fn restore(&mut self, history: Vec<Message>) {
        self.history = history;
        self.update_tokens(None);
    }
}
