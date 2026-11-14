use serde::{Deserialize, Serialize};

pub struct Completion {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    pub total_tokens: u32,
    // pub message: Message,
    // pub usage: Usage,
}

pub struct Usage {
    // pub prompt_tokens: u32,
    // pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Message {
    System {
        content: String,
    },
    User {
        content: String,
    },
    Assistant {
        content: String,
        tool_calls: Vec<ToolCall>,
    },
    Tool {
        tool_call_id: String,
        content: String,
    },
}

impl Message {
    pub fn content(&self) -> &str {
        match self {
            Self::System { content }
            | Self::User { content }
            | Self::Assistant { content, .. }
            | Self::Tool { content, .. } => content,
        }
    }
    pub fn tool_calls(&self) -> &[ToolCall] {
        match self {
            Self::System { .. }
            | Self::User { .. }
            | Self::Tool { .. } => &[],
            Self::Assistant { tool_calls, .. } => tool_calls
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}
