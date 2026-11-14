use gamma::{agent::Agent, message::Message, tools::{edit_file::Edit, grep::Grep, ls::Ls, read_file::ReadFile, registry::ToolRegistry, shell_command::ShellCommand, write_file::WriteFile}};
use rustyline::error::ReadlineError;


const SYSTEM_PROMPT: &str = "You are an expert javascript developer";
const CONTEXT_SIZE: u32 = 32000;
const LLM_URL: &str = "http://localhost:8080/v1/";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let system_prompt = SYSTEM_PROMPT;

    println!("Hello, I'm Gamma, how can I help you today?");

    let mut tools = ToolRegistry::new();
    tools.register(Box::new(Ls::new(std::env::current_dir()?)));
    tools.register(Box::new(ReadFile::new(std::env::current_dir()?)));
    tools.register(Box::new(WriteFile::new(std::env::current_dir()?)));
    tools.register(Box::new(Grep::new()));
    tools.register(Box::new(ShellCommand::new()));
    tools.register(Box::new(Edit::new()));

    let mut agent = Agent::new(LLM_URL, system_prompt, tools, CONTEXT_SIZE);

    let mut rl = rustyline::DefaultEditor::new()?;

    loop {
        let readline = rl.readline("> ");
        println!("");
        match readline {
            Ok(line) if line.trim().is_empty() => continue,
            // TODO Sposta in una funzione il match
            Ok(line) => match line.as_str() {
                "/quit" => std::process::exit(0),
                "/compact" => agent.compact().await?,
                line => {
                    let response: Message = agent.chat(line).await?;
                    println!("$ {}", response.content());
                }
            },
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => break,
            _ => {
                println!("Bye");
                break;
            }
        }
    }

    Ok(())
}
