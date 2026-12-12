use std::io::Write;

use gamma::{Agent, Client, TerminalChannel};

// AZURE
// const LLM_URL: &str = "https://ema-ai-playground-resource.openai.azure.com/openai/v1/";
// const MODEL_NAME: &str = "gpt-5.6-sol";

// LOCAL
const LLM_URL: &str = "http://localhost:8080/v1/";
const MODEL_NAME: &str = "gemma-4";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Hello, I'm Gamma, how can I help you today?");

    let api_key = std::env::var("API_KEY").ok();

    let terminal = TerminalChannel::new();
    let llm = Box::new(Client::new(LLM_URL, MODEL_NAME, api_key));
    let agent = Agent::new(llm);

    print!("Γ ");
    std::io::stdout().flush()?;

    let mut prompt = String::new();
    std::io::stdin().read_line(&mut prompt)?;
    println!();

    chat(&agent, prompt.trim(), &terminal).await;
    Ok(())
}

async fn chat(agent: &Agent, line: &str, terminal: &TerminalChannel) {
    match agent.chat(line).await {
        Ok(reply) => println!("{reply}\n"),
        Err(e) => terminal.error(&format!("error: {e:#}")),
    }
}
