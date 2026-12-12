use std::path::Path;

use gamma::{Agent, Client, TerminalChannel, build_system_prompt};
use rustyline::error::ReadlineError;

const SYSTEM_PROMPT: &str = "You are a coding assistant";

// AZURE
// const LLM_URL: &str = "https://ema-ai-playground-resource.openai.azure.com/openai/v1/";
// const MODEL_NAME: &str = "gpt-5.6-sol";

// LOCAL
const LLM_URL: &str = "http://localhost:8080/v1/";
const MODEL_NAME: &str = "gemma-4";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Hello, I'm Gamma, how can I help you today?");

    let system_prompt = build_system_prompt(SYSTEM_PROMPT, Path::new("."));

    let api_key = std::env::var("API_KEY").ok();

    let terminal = TerminalChannel::new();
    let llm = Box::new(Client::new(LLM_URL, MODEL_NAME, api_key));
    let mut agent = Agent::new(llm, &system_prompt);

    let mut rl = rustyline::DefaultEditor::new()?;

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
            prompt => chat(&mut agent, prompt, &terminal).await,
        }
    }
    Ok(())
}

async fn chat(agent: &mut Agent, line: &str, terminal: &TerminalChannel) {
    match agent.chat(line).await {
        Ok(reply) => println!("{reply}\n"),
        Err(e) => terminal.error(&format!("error: {e:#}")),
    }
}
