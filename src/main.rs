use std::io::Write;
use std::path::Path;

use crossterm::style::Stylize;
use gamma::highlighter::PromptHelper;
use gamma::{
    Agent, Client, SessionStore, ToolCall,
    tools::{Edit, Grep, Ls, ReadFile, ShellCommand, ToolRegistry, WriteFile},
};
use rustyline::error::ReadlineError;

const SYSTEM_PROMPT: &str = "You are an expert javascript developer";
const CONTEXT_SIZE: u32 = 32000;
const LLM_URL: &str = "http://localhost:8080/v1/";
const SESSIONS_DIR: &str = ".gamma/sessions";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!(
        "{}",
        "Hello, I'm Gamma, how can I help you today?".to_string()
            .bold()
            .magenta()
    );

    let system_prompt = gamma::system_prompt::build_system_prompt(SYSTEM_PROMPT, Path::new("."));
    let session_store = SessionStore::new(Path::new(SESSIONS_DIR))?;

    let mut tools = ToolRegistry::new();
    tools.register(Ls::new(std::env::current_dir()?));
    tools.register(ReadFile::new(std::env::current_dir()?));
    tools.register(WriteFile::new(std::env::current_dir()?));
    tools.register(Grep::new());
    tools.register(ShellCommand::new());
    tools.register(Edit::new());

    let llm = Box::new(Client::new(LLM_URL));
    let mut agent = Agent::new(
        llm,
        Box::new(ask_permission),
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
                println!("Error: {e}");
                break;
            }
        };
        let _ = rl.add_history_entry(prompt.as_str());
        println!();

        match prompt.trim() {
            "/quit" => break,
            "" => continue,
            "/compact" => agent.compact().await?,
            "/resume" => {
                let result = agent.resume()?;
                let msg = if let Some(_r) = result {
                    "[Session restored]"
                } else {
                    "[Session not found]"
                };
                println!("{msg}");
            }
            prompt => chat(&mut agent, prompt).await,
        }
    }

    Ok(())
}

async fn chat(agent: &mut Agent, line: &str) {
    let result = agent.chat(line).await.map(|msg| termimad::print_text(&msg));
    if let Err(e) = result {
        eprintln!("error: {e:#}");
    }
}

fn ask_permission(call: &ToolCall) -> bool {
    let term = console::Term::stdout();
    print!(
        "Proceed with the execution of {} with these arguments: {}? [y/N]",
        call.name, call.arguments
    );
    let _ = std::io::stdout().flush();

    match term.read_char() {
        Ok(c) => {
            let _ = term.write_line(&c.to_string());
            c == 'y'
        }
        _ => false,
    }
}
