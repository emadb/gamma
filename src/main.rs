use crate::{agent::Agent, message::Message, tools::{ls::Ls, registry::{ToolRegistry, ToolSpec}}};

mod openai_client;
mod context;
mod message;
mod agent;
mod tools;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let system_prompt = "You are an expert javascript developer";

    println!("Hi, I'm gamma");


    let mut tools = ToolRegistry::new();
    tools.register(Box::new(Ls::new(std::env::current_dir()?)));
    let mut agent = Agent::new("http://localhost:8080/v1/", system_prompt, tools);


    loop {
        let mut rl = rustyline::DefaultEditor::new()?;
        let readline = rl.readline("> ");
        println!("");
        match readline {
            Ok(line) => match line.as_str() {
                "/quit" => std::process::exit(0),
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
