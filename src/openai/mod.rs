use serde::{Deserialize, Serialize};

pub mod client;
mod openai_tool;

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
    total_tokens: u32,
}
