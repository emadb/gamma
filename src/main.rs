use crate::{
    agent::Agent, message::Message, tools::{edit_file::Edit, grep::Grep, ls::Ls, read_file::ReadFile, registry::ToolRegistry, shell_command::ShellCommand, write_file::WriteFile},
};

mod agent;
mod context;
mod message;
mod openai;
mod tools;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let system_prompt = "You are an expert javascript developer";

    println!("Hi, I'm gamma");

    let mut tools = ToolRegistry::new();
    tools.register(Box::new(Ls::new(std::env::current_dir()?)));
    tools.register(Box::new(ReadFile::new(std::env::current_dir()?)));
    tools.register(Box::new(WriteFile::new(std::env::current_dir()?)));
    tools.register(Box::new(Grep::new()));
    tools.register(Box::new(ShellCommand::new()));
    tools.register(Box::new(Edit::new()));

    let mut agent = Agent::new("http://localhost:8080/v1/", system_prompt, tools, 3200);

    loop {
        let mut rl = rustyline::DefaultEditor::new()?;
        let readline = rl.readline("> ");
        println!("");
        match readline {
            Ok(line) => match line.as_str() {
                "/quit" => std::process::exit(0),
                "/compact" => agent.compact().await?,
                line => {
                    let response: Message = agent.chat(line).await?;
                    println!("$ {}", response.content());
                }
            },
            _ => {
                println!("Bye");
                break;
            }
        }
    }

    Ok(())
}
