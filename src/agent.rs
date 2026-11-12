use crate::{
    context::Context,
    message::{Message, ToolCall},
    openai::openai_client::OpenaiClient,
    tools::{ToolResult, registry::ToolRegistry},
};

const MAX_ITERATIONS: u8 = 10;

pub struct Agent {
    context: Context,
    client: OpenaiClient,
    tools: ToolRegistry,
}

impl Agent {
    pub fn new(base_url: &str, system_prompt: &str, tools: ToolRegistry) -> Self {
        Self {
            context: Context::new(&system_prompt),
            client: OpenaiClient::new(&base_url),
            tools: tools,
        }
    }

    pub async fn chat(&mut self, prompt: &str) -> anyhow::Result<Message> {
        self.context.push_user(prompt);
        for _ in 0..MAX_ITERATIONS {
            let message = self
                .client
                .send(self.context.messages(), self.tools.specs())
                .await?;
            self.context.push_assistant(message.clone());
            let tools: Vec<crate::message::ToolCall> = match &message {
                Message::Assistant {
                    content: _,
                    tool_calls,
                } => tool_calls.clone(),
                _ => {
                    vec![]
                }
            };

            if tools.is_empty() {
                return Ok(message);
            }

            for t in tools {
                let result = self.execute_tool(t).await;
                self.context.push_tool(result);
            }
        }
        anyhow::bail!("max iterations ({MAX_ITERATIONS}) reached")
    }

    async fn execute_tool(&self, tool_call: ToolCall) -> ToolResult {
        match self.tools.get(&tool_call.name) {
            Some(tool) => match tool.execute(tool_call.arguments).await {
                Ok(content) => ToolResult {
                    id: tool_call.id,
                    content,
                },
                Err(e) => ToolResult {
                    id: tool_call.id,
                    content: e.to_string(),
                },
            },
            None => ToolResult {
                id: String::from("unknown"),
                content: format!("Unknown tool: {}", tool_call.name),
            },
        }
    }
}
