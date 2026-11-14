use std::io::Write;

use crate::{
    context::Context,
    message::{Message, ToolCall},
    openai::openai_client::OpenaiClient,
    tools::{ToolResult, registry::ToolRegistry},
};

const MAX_ITERATIONS: u8 = 10;
const SUMMARY_PROMPT: &str = "\
    Summarize the work done so far in this conversation, so that you can continue \
    the work starting from this summary alone. Include:
    - the goal requested by the user;
    - the decisions made and the reasons behind them;
    - the files read, created or modified, with their full paths;
    - the current state: what works, what doesn't, any errors still open;
    - the remaining steps.
    Do not include file contents: you can read the files again if needed.";

pub struct Agent {
    context: Context,
    client: OpenaiClient,
    tools: ToolRegistry,
}

impl Agent {
    pub fn new(base_url: &str, system_prompt: &str, tools: ToolRegistry, context_size: u32) -> Self {
        Self {
            context: Context::new(&system_prompt, context_size),
            client: OpenaiClient::new(&base_url),
            tools: tools,
        }
    }

    pub async fn chat(&mut self, prompt: &str) -> anyhow::Result<Message> {
        self.context.push_user(prompt);
        for _ in 0..MAX_ITERATIONS {
            self.context.compact_if_needed();

            let completion = self
                .client
                .send(self.context.messages(), self.tools.specs())
                .await?;
            self.context.update_tokens(completion.usage.total_tokens);
            self.context.push_assistant(completion.message.clone());
            let tools: Vec<crate::message::ToolCall> = match &completion.message {
                Message::Assistant {
                    content: _,
                    tool_calls,
                } => tool_calls.clone(),
                _ => {
                    vec![]
                }
            };

            if tools.is_empty() {
                return Ok(completion.message);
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
            Some(tool) => {
                if self.ask_permission(tool_call.name, &tool_call.arguments) {
                    match tool.execute(tool_call.arguments).await {
                        Ok(content) => ToolResult {
                            id: tool_call.id,
                            content,
                        },
                        Err(e) => ToolResult {
                            id: tool_call.id,
                            content: e.to_string(),
                        },
                    }
                } else {
                    ToolResult {
                        id: tool_call.id,
                        content: String::from("User has blocked the execution"),
                    }
                }
            },
            None => ToolResult {
                id: String::from(tool_call.id),
                content: format!("Unknown tool: {}", tool_call.name),
            },
        }
    }

    fn ask_permission(&self, tool_name: String, args: &String) -> bool {
        let term = console::Term::stdout();
        print!("Proceed with the execution of {tool_name} with these arguments: {args}? [y/N]");
        let _ = std::io::stdout().flush();

        match term.read_char() {
            Ok(c) => {
                let _ = term.write_line(&c.to_string());
                c == 'y'
            },
            _ => false,
        }
    }

    pub async fn compact(&mut self) -> anyhow::Result<()> {
        let summary = self.chat(SUMMARY_PROMPT).await?;
        self.context.reset(summary.content());
        Ok(())
    }

}
