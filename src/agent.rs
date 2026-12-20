use crate::{
    context::Context,
    llm::Llm,
    message::{Completion, Message, ToolCall},
    session_store::{SessionInfo, SessionStore},
    tools::{ToolRegistry, ToolResult},
    user_channel::Channel,
};
const MAX_RESULT_CHARS: usize = 20_000;
const MAX_ITERATIONS: u8 = 50;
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
    llm: Box<dyn Llm>,
    tools: ToolRegistry,
    user_channel: Channel,
    session_store: SessionStore,
}

impl Agent {
    pub fn new(
        llm: Box<dyn Llm>,
        user_channel: Channel,
        system_prompt: &str,
        tools: ToolRegistry,
        context_size: u32,
        session_store: SessionStore,
    ) -> Self {
        Self {
            context: Context::new(system_prompt, context_size),
            llm,
            tools,
            user_channel,
            session_store,
        }
    }

    pub async fn chat(&mut self, prompt: &str) -> anyhow::Result<String> {
        let checkpoint = self.context.len();
        self.context.push_user(prompt);
        let result = self.run_turn().await;
        if result.is_err() {
            self.context.truncate(checkpoint);
        }
        self.session_store.save(self.context.messages())?;
        result
    }

    pub async fn compact(&mut self) -> anyhow::Result<()> {
        let mut messages = self.context.messages().to_vec();
        messages.push(Message::User {
            content: SUMMARY_PROMPT.to_string(),
        });
        let completion = self.llm.send(&messages, &[], &|_| {}).await?;
        self.context.reset(completion.content.as_str());

        Ok(())
    }

    pub fn resume(&mut self) -> anyhow::Result<Option<String>> {
        let result: Option<(String, Vec<Message>)> = self.session_store.load()?;
        if let Some((file, history)) = result {
            self.context.restore(history);
            return Ok(Some(file));
        }
        Ok(None)
    }

    pub fn sessions(&self) -> anyhow::Result<Vec<SessionInfo>> {
        self.session_store.list()
    }

    pub fn resume_session(&mut self, id: &str) -> anyhow::Result<()> {
        let history = self.session_store.load_id(id)?;
        self.context.restore(history);
        Ok(())
    }

    async fn run_turn(&mut self) -> anyhow::Result<String> {
        for _ in 0..MAX_ITERATIONS {
            self.context.prune_tool_outputs();

            let Completion {
                content,
                tool_calls,
                total_tokens,
            } = self
                .llm
                .send(self.context.messages(), &self.tools.specs(), &|t| {
                    self.user_channel.print_token(t)
                })
                .await?;

            self.context.update_tokens(total_tokens);
            self.context
                .push_assistant(content.clone(), tool_calls.clone());

            if tool_calls.is_empty() {
                return Ok(content);
            }

            for t in tool_calls {
                let result = self.execute_tool(&t).await;
                self.user_channel.print_tool_result(&t, &result.content);
                self.context.push_tool(result);
            }
        }
        Ok(format!(
            "[stopped after {MAX_ITERATIONS} tool iterations, send a message to continue]"
        ))
    }

    async fn execute_tool(&self, tool_call: &ToolCall) -> ToolResult {
        let Some(tool) = self.tools.get(&tool_call.name) else {
            let specs: Vec<String> = self.tools.specs().iter().map(|t| t.name.clone()).collect();
            return ToolResult {
                id: tool_call.id.clone(),
                content: format!(
                    "Unknown tool: {}. Available tools: {}",
                    tool_call.name,
                    specs.join(", ")
                ),
            };
        };
        if !tool.is_read_only() && !self.user_channel.ask_permission(tool_call) {
            return ToolResult {
                id: tool_call.id.clone(),
                content: String::from(
                    "The user doesn’t want to proceed with this tool use. The tool use was rejected. STOP what you are doing and wait for the user to tell you how to proceed.",
                ),
            };
        }

        match tool.execute(&tool_call.arguments).await {
            Ok(content) => ToolResult {
                id: tool_call.id.clone(),
                content: cap_content(&tool_call.id, content),
            },
            Err(e) => ToolResult {
                id: tool_call.id.clone(),
                content: format!("Error: {e:#}"),
            },
        }
    }
}

fn cap_content(id: &String, content: String) -> String {
    let total = content.chars().count();
    if total <= MAX_RESULT_CHARS {
        return content;
    }
    let path = format!(".gamma/tool-output/{id}.txt");
    let _ = std::fs::create_dir_all(".gamma/tool-output");
    let _ = std::fs::write(&path, &content);

    let head: String = content.chars().take(MAX_RESULT_CHARS / 4).collect();
    let tail: String = content
        .chars()
        .skip(total - MAX_RESULT_CHARS * 3 / 4)
        .collect();
    format!(
        "{head}\n[... {} chars truncated. Full output: {path} (use read_file with offset) ...]\n{tail}",
        total - MAX_RESULT_CHARS
    )
}
