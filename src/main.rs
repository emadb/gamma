use serde_json::json;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let prompt = "What is the event loop?";

    println!("I'm gamma");

    let client = reqwest::Client::new();

    let body = json!({
        "model": "gemma4",
        "messages": [{
            "role": "system",
            "content": "You are an expert javascript coder."
        }, {
            "role": "user",
            "content": prompt
        }],
        "stream": false,
    });

    let request = client
        .post("http://localhost:8080/v1/chat/completions")
        .json(&body)
        .send()
        .await?;

    println!("{:?}", request.text().await?);

    Ok(())
}
