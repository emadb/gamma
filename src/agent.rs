use std::io::Write;

use crate::{
    context::Context, message::{Message, ToolCall}, openai::client::Client, tools::{ToolRegistry, ToolResult},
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
    client: Client,
    tools: ToolRegistry,
}

impl Agent {
    pub fn new(base_url: &str, system_prompt: &str, tools: ToolRegistry, context_size: u32) -> Self {
        Self {
            context: Context::new(system_prompt, context_size),
            client: Client::new(base_url),
            tools,
        }
    }

    pub async fn chat(&mut self, prompt: &str) -> anyhow::Result<Message> {
        let checkpoint = self.context.len();
        self.context.push_user(prompt);
        let result = self.run_turn().await;
        if result.is_err() {
            self.context.truncate(checkpoint);
        }
        result
    }

    async fn run_turn(&mut self) -> anyhow::Result<Message> {
        for _ in 0..MAX_ITERATIONS {
            self.context.prune_tool_outputs();

            let completion = self
                .client
                .send(self.context.messages(), self.tools.specs())
                .await?;
            self.context.update_tokens(completion.usage.total_tokens);
            self.context.push_assistant(completion.message.clone());
            let tools = completion.message.tool_calls();

            if tools.is_empty() {
                return Ok(completion.message);
            }

            for t in tools {
                let result = self.execute_tool(t).await;
                self.context.push_tool(result);
            }
        }
        anyhow::bail!("[stopped after {MAX_ITERATIONS} tool iterations, send a message to continue]")
    }

    async fn execute_tool(&self, tool_call: &ToolCall) -> ToolResult {

        let Some(tool) = self.tools.get(&tool_call.name) else {
            return ToolResult {
                id: tool_call.id.clone(),
                content: format!("Unknown tool: {}", tool_call.name),
            }
        };

        if !self.ask_permission(&tool_call.name, &tool_call.arguments) {
            return ToolResult {
                id: tool_call.id.clone(),
                content: String::from("User has blocked the execution"),
            };
        }

        match tool.execute(&tool_call.arguments).await {
            Ok(content) => ToolResult {
                id: tool_call.id.clone(),
                content,
            },
            Err(e) => ToolResult {
                id: tool_call.id.clone(),
                content: e.to_string(),
            },
        }
    }

    fn ask_permission(&self, tool_name: &String, args: &String) -> bool {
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
