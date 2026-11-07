use crate::openai_client::OpenaiClient;

mod openai_client;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let prompt = String::from("What is the hello word program of javascript?");

    println!("I'm gamma");

    let client = OpenaiClient{};
    let response = client.send(prompt).await?;
    println!("> {}", response);

    Ok(())
}
