use gamma::{Agent, Message, tools::{Edit, Grep, Ls, ReadFile, ShellCommand, ToolRegistry, WriteFile}};
use rustyline::error::ReadlineError;


const SYSTEM_PROMPT: &str = "You are an expert javascript developer";
const CONTEXT_SIZE: u32 = 32000;
const LLM_URL: &str = "http://localhost:8080/v1/";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let system_prompt = SYSTEM_PROMPT;

    println!("Hello, I'm Gamma, how can I help you today?");

    let mut tools = ToolRegistry::new();
    tools.register(Ls::new(std::env::current_dir()?));
    tools.register(ReadFile::new(std::env::current_dir()?));
    tools.register(WriteFile::new(std::env::current_dir()?));
    tools.register(Grep::new());
    tools.register(ShellCommand::new());
    tools.register(Edit::new());

    let mut agent = Agent::new(LLM_URL, system_prompt, tools, CONTEXT_SIZE);

    let mut rl = rustyline::DefaultEditor::new()?;

    loop {
        let line = match rl.readline("> ") {
            Ok(line) => line,
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => break,
            Err(e) => {println!("Error: {e}"); break;},
        };

        println!();

        match line.trim() {
            "/quit" => break,
            "/compact" => agent.compact().await?,
            line => {
                report(agent.chat(line).await.map(|msg| println!("$ {}", msg.content())));
            }
        }
    }

    Ok(())
}
fn report(result: anyhow::Result<()>) {
    if let Err(e) = result {
        eprintln!("error: {e:#}");
    }
}

