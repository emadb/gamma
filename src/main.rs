use crate::{context::Context, message::Message, openai_client::OpenaiClient};

mod openai_client;
mod context;
mod message;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let system_prompt = "You are an expert javascript developer";
    let prompt = String::from("What is the hello word program of javascript?");

    println!("I'm gamma");

    let mut context = Context::new(system_prompt);
    context.push_user(prompt);

    let client = OpenaiClient::new("http://localhost:8080/v1/");
    let response: Message = client.send(context.messages()).await?;
    println!("> {}", response.content());

    Ok(())
}
