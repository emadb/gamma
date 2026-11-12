use crate::{message::Message, tools::ToolResult};

pub struct Context {
    history: Vec<Message>,
}

impl Context {
    pub fn new(system_prompt: &str) -> Self {
        Context {
            history: vec![Message::System {
                content: system_prompt.to_string(),
            }],
        }
    }

    pub fn messages(&self) -> &[Message] {
        &self.history
    }

    pub fn push_user(&mut self, prompt: &str) {
        self.history.push(Message::User {
            content: prompt.to_string(),
        });
    }

    pub fn push_assistant(&mut self, message: Message) {
        self.history.push(message);
    }

    pub fn push_tool(&mut self, tool_result: ToolResult) {
        self.history.push(Message::Tool {
            tool_call_id: tool_result.id,
            content: tool_result.content,
        });
    }
}
