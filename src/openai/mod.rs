use serde::{Deserialize, Serialize};

mod openai_tool;
pub mod client;

pub use openai_tool::OpenaiToolCall;


// REQUEST
#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<OpenAiMessage>,
    stream: bool,
    tools: serde_json::Value,
}

// RESPONSE

#[derive(Debug, Deserialize)]
struct OpenAiResponse {
    // id: String,
    // object: String,
    // created: u64,
    // model: String,
    // system_fingerprint: Option<String>,
    choices: Vec<Choice>,
    usage: Usage,
    // timings: Option<Timings>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    // index: u32,
    // finish_reason: Option<String>,
    message: OpenAiMessage,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenAiMessage {
    role: String,
    content: Option<String>,
    // TODO: Servono questi attributi?
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tool_calls: Vec<OpenaiToolCall>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Usage {
    completion_tokens: u32,
    prompt_tokens: u32,
    total_tokens: u32,
    // prompt_tokens_details: Option<PromptTokensDetails>,
}

// #[derive(Debug, Deserialize)]
// struct PromptTokensDetails {
//     cached_tokens: u32,
// }

// #[derive(Debug, Deserialize)]
// struct Timings {
//     cache_n: u32,
//     prompt_n: u32,
//     prompt_ms: f64,
//     prompt_per_token_ms: f64,
//     prompt_per_second: f64,
//     predicted_n: u32,
//     predicted_ms: f64,
//     predicted_per_token_ms: f64,
//     predicted_per_second: f64,
// }
