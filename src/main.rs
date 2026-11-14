use std::io::Write;

use gamma::{Agent, Client, ToolCall, tools::{Edit, Grep, Ls, ReadFile, ShellCommand, ToolRegistry, WriteFile}};
use rustyline::error::ReadlineError;

const SYSTEM_PROMPT: &str = "You are an expert javascript developer";
const CONTEXT_SIZE: u32 = 32000;
const LLM_URL: &str = "http://localhost:8080/v1/";
const INSTRUCTIONS_FILE: &str = "AGENTS.md";

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    let system_prompt = build_system_prompt(SYSTEM_PROMPT);
    println!("Hello, I'm Gamma, how can I help you today?");

    let mut tools = ToolRegistry::new();
    tools.register(Ls::new(std::env::current_dir()?));
    tools.register(ReadFile::new(std::env::current_dir()?));
    tools.register(WriteFile::new(std::env::current_dir()?));
    tools.register(Grep::new());
    tools.register(ShellCommand::new());
    tools.register(Edit::new());

    let llm = Box::new(Client::new(LLM_URL));
    let mut agent = Agent::new(llm, Box::new(ask_permission), &system_prompt, tools, CONTEXT_SIZE);

    let mut rl = rustyline::DefaultEditor::new()?;

    loop {
        let prompt = match rl.readline("> ") {
            Ok(line) => line,
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => break,
            Err(e) => {println!("Error: {e}"); break;},
        };
        let _ = rl.add_history_entry(prompt.as_str());
        println!();

        match prompt.trim() {
            "/quit" => break,
            "" => break,
            "/compact" => agent.compact().await?,
            "/resume" => {
                let result = agent.resume()?;
                if let Some(r) = result { println!("[Session restored: {r}]") } else { println!("[Session not found]") }
            },
            prompt => chat(&mut agent, prompt).await,
        }
    }

    Ok(())
}

fn build_system_prompt(system_prompt: &str) -> String {
    match std::fs::read_to_string(INSTRUCTIONS_FILE) {
        Ok(instructions) => format!("{system_prompt}\n\n# Project instructions ({INSTRUCTIONS_FILE})\n\n{instructions}"),
        _ => system_prompt.to_string()
    }
}

async fn chat(agent: &mut Agent, line: &str) {
    let result = agent.chat(line).await.map(|msg| println!("$ {}", msg));
    if let Err(e) = result {
        eprintln!("error: {e:#}");
    }
}

fn ask_permission(call: &ToolCall) -> bool {
    let term = console::Term::stdout();
    print!("Proceed with the execution of {} with these arguments: {}? [y/N]", call.name, call.arguments);
    let _ = std::io::stdout().flush();

    match term.read_char() {
        Ok(c) => {
            let _ = term.write_line(&c.to_string());
            c == 'y'
        },
        _ => false,
    }
}
