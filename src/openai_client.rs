use serde::{Deserialize, Serialize};

pub struct OpenaiClient {

}

impl OpenaiClient {
    pub async fn send(&self, prompt: String) -> anyhow::Result<String> {
        let client = reqwest::Client::new();

        let body = ChatRequest{
            model: String::from("gemma4"),
            messages: vec![
                Message{
                    role: String::from("system"),
                    content: String::from("You are an expert javascript coder."),
                },
                Message{
                role: String::from("user"),
                    content: prompt
                }],
            stream: false,
        };

        let response = client
            .post("http://localhost:8080/v1/chat/completions")
            .json(&body)
            .send()
            .await?;


        let ress: OpenAiResponse = response.json::<OpenAiResponse>().await?;
        Ok(ress.choices[0].message.content.clone())
    }
}

// REQUEST
#[derive(Debug, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    pub stream: bool,
}


// RESPONSE

#[derive(Deserialize)]
struct OpenAiResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub system_fingerprint: Option<String>,
    pub choices: Vec<Choice>,
    // pub usage: Usage,
    // pub timings: Option<Timings>,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    pub index: u32,
    pub finish_reason: Option<String>,
    pub message: Message,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct Usage {
    pub completion_tokens: u32,
    pub prompt_tokens: u32,
    pub total_tokens: u32,
    pub prompt_tokens_details: Option<PromptTokensDetails>,
}

#[derive(Debug, Deserialize)]
pub struct PromptTokensDetails {
    pub cached_tokens: u32,
}

#[derive(Debug, Deserialize)]
pub struct Timings {
    pub cache_n: u32,
    pub prompt_n: u32,
    pub prompt_ms: f64,
    pub prompt_per_token_ms: f64,
    pub prompt_per_second: f64,
    pub predicted_n: u32,
    pub predicted_ms: f64,
    pub predicted_per_token_ms: f64,
    pub predicted_per_second: f64,
}

