use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::{message::Message, tools::registry::ToolSpec};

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

    pub async fn send(&self, messages: &[Message], tools: Vec<ToolSpec>) -> anyhow::Result<Message> {

        let body = ChatRequest{
            model: String::from("gemma4"),
            messages: messages,
            stream: false,
            tools: tools_json(&tools),
        };

        let response = self.http_client
            .post(format!("{}chat/completions", self.base_url))
            .json(&body)
            .send()
            .await?;

        let ress: OpenAiResponse = response.json::<OpenAiResponse>().await?;
        let chat_response = Message::Assistant { content: ress.choices[0].message.content.clone() };
        Ok(chat_response)
    }
}

// #[derive(Serialize)]
// #[serde(tag = "type", content = "function", rename_all = "lowercase")]
// pub enum ToolS<'a> {
//     Function(&'a ToolSpec),
// }

fn tools_json(specs: &[ToolSpec]) -> serde_json::Value {
    let jtool: Vec<_> = specs
        .iter()
        .map(|t| {
            serde_json::json!({
                "type": "function",
                "function": {
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.parameters,
                }
            })
        })
        .collect();
    serde_json::json!(jtool)
}

// REQUEST
#[derive(Debug, Serialize)]
struct ChatRequest<'a> {
    model: String,
    messages: &'a [Message],
    stream: bool,
    tools: serde_json::Value,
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
    message: OpenAiMessage,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenAiMessage {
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

