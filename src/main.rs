use crate::openai_client::{ChatResponse, OpenaiClient};

mod openai_client;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let prompt = String::from("What is the hello word program of javascript?");

    println!("I'm gamma");

    let client = OpenaiClient::new("http://localhost:8080/v1/");
    let response: ChatResponse = client.send(prompt).await?;
    println!("> {}", response.content);

    Ok(())
}
