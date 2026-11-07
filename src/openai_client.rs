use reqwest::Client;
use serde::{Deserialize, Serialize};

pub struct OpenaiClient {
    http_client: Client,
    base_url: String,
}

impl OpenaiClient {

    pub fn new(base_url: &str) -> Self {
        Self {
            http_client:  reqwest::Client::new(),
            base_url: base_url.to_string()
        }
    }

    pub async fn send(&self, prompt: String) -> anyhow::Result<ChatResponse> {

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

        let response = self.http_client
            .post(format!("{}chat/completions", self.base_url))
            .json(&body)
            .send()
            .await?;

        let ress: OpenAiResponse = response.json::<OpenAiResponse>().await?;
        let chat_response = ChatResponse{
            role: ress.choices[0].message.role.clone(),
            content: ress.choices[0].message.content.clone(),
        };
        Ok(chat_response)
    }
}

pub struct ChatResponse {
    pub role: String,
    pub content: String
}

// REQUEST
#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    stream: bool,
}


// RESPONSE

#[derive(Deserialize)]
struct OpenAiResponse {
    id: String,
    object: String,
    created: u64,
    model: String,
    system_fingerprint: Option<String>,
    choices: Vec<Choice>,
    // usage: Usage,
    // timings: Option<Timings>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    index: u32,
    finish_reason: Option<String>,
    message: Message,
}

#[derive(Debug, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct Usage {
    completion_tokens: u32,
    prompt_tokens: u32,
    total_tokens: u32,
    prompt_tokens_details: Option<PromptTokensDetails>,
}

#[derive(Debug, Deserialize)]
struct PromptTokensDetails {
    cached_tokens: u32,
}

#[derive(Debug, Deserialize)]
struct Timings {
    cache_n: u32,
    prompt_n: u32,
    prompt_ms: f64,
    prompt_per_token_ms: f64,
    prompt_per_second: f64,
    predicted_n: u32,
    predicted_ms: f64,
    predicted_per_token_ms: f64,
    predicted_per_second: f64,
}

