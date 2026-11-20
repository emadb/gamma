use std::path::Path;
use std::sync::Arc;

use crossterm::style::Stylize;
use gamma::{
    Agent, Client, PromptHelper, SessionStore, TerminalChannel, build_system_prompt,
    tools::{EditFile, Grep, Ls, ReadFile, ShellCommand, ToolRegistry, WriteFile},
};
use rustyline::error::ReadlineError;

const SYSTEM_PROMPT: &str = "You are a coding assistant";
const CONTEXT_SIZE: u32 = 32000;

// AZURE
const LLM_URL: &str = "https://ema-ai-playground-resource.openai.azure.com/openai/v1/";
const MODEL_NAME: &str = "gpt-5.6-sol";

// LOCAL
// const LLM_URL: &str = "http://localhost:8080/v1/";
// const MODEL_NAME: &str = "gemma-4";

const SESSIONS_DIR: &str = ".gamma/sessions";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!(
        "{}",
        "Hello, I'm Gamma, how can I help you today?"
            .to_string()
            .bold()
            .magenta()
    );

    let system_prompt = build_system_prompt(SYSTEM_PROMPT, Path::new("."));
    let session_store = SessionStore::new(Path::new(SESSIONS_DIR))?;

    let mut tools = ToolRegistry::new();
    tools.register(Ls::new(std::env::current_dir()?));
    tools.register(ReadFile::new(std::env::current_dir()?));
    tools.register(WriteFile::new(std::env::current_dir()?));
    tools.register(Grep::new(std::env::current_dir()?));
    tools.register(ShellCommand::new());
    tools.register(EditFile::new(std::env::current_dir()?));

    let api_key = std::env::var("API_KEY").ok();

    let terminal = Arc::new(TerminalChannel::new());
    let llm = Box::new(Client::new(LLM_URL, MODEL_NAME, api_key));
    let mut agent = Agent::new(
        llm,
        terminal.clone(),
        &system_prompt,
        tools,
        CONTEXT_SIZE,
        session_store,
    );

    let mut rl = rustyline::Editor::new()?;
    rl.set_helper(Some(PromptHelper));

    loop {
        let prompt = match rl.readline("Γ ") {
            Ok(line) => line,
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => break,
            Err(e) => {
                terminal.error(&format!("Error: {e}"));
                break;
            }
        };
        let _ = rl.add_history_entry(prompt.as_str());
        println!();

        match prompt.trim() {
            "/quit" => break,
            "" => continue,
            "/compact" => agent.compact().await?,
            "/yolo on" => {
                terminal.set_yolo_on();
                terminal.info("[YOLO mode on]");
            }
            "/yolo off" => {
                terminal.set_yolo_off();
                terminal.info("[YOLO mode off]");
            }
            "/resume" => {
                let result = agent.resume()?;
                let msg = if let Some(_r) = result {
                    "[Session restored]"
                } else {
                    "[Session not found]"
                };
                terminal.info(msg);
            }
            prompt => chat(&mut agent, prompt, &terminal).await,
        }
    }
    Ok(())
}

async fn chat(agent: &mut Agent, line: &str, terminal: &Arc<TerminalChannel>) {
    match agent.chat(line).await {
        Ok(_) => terminal.info(""),
        Err(e) => terminal.error(&format!("error: {e:#}")),
    }
}
