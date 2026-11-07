use crate::{agent::Agent, context::Context, message::Message, openai_client::OpenaiClient};

mod openai_client;
mod context;
mod message;
mod agent;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let system_prompt = "You are an expert javascript developer";

    println!("Hi, I'm gamma");

    let mut agent = Agent::new(system_prompt, "http://localhost:8080/v1/");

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
