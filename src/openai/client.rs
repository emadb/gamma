use anyhow::{Context, bail};
use async_trait::async_trait;

use crate::{
    llm::Llm,
    message::{Completion, Message, ToolCall},
    openai::{ChatRequest, OpenAiMessage, OpenAiResponse, openai_tool::OpenaiToolCall},
    tools::ToolSpec,
};

pub struct Client {
    http_client: reqwest::Client,
    base_url: String,
    model: String,
    api_key: Option<String>,
}

impl Client {
    pub fn new(base_url: &str, model: &str, api_key: Option<String>) -> Self {
        Self {
            http_client: reqwest::Client::new(),
            base_url: base_url.to_string(),
            api_key,
            model: model.to_string(),
        }
    }
}

#[async_trait(?Send)]
impl Llm for Client {
    async fn send(&self, messages: &[Message], tools: &[ToolSpec]) -> anyhow::Result<Completion> {
        let body = ChatRequest {
            model: self.model.clone(),
            messages: messages.iter().map(to_openai).collect(),
            stream: false,
            tools: tools_json(tools),
        };

        let mut request = self
            .http_client
            .post(format!("{}chat/completions", self.base_url))
            .json(&body);

        if let Some(key) = &self.api_key {
            request = request.bearer_auth(key);
        }
        let response = request.send().await?;

        if !response.status().is_success() {
            bail!("Server error: {:?}", response.text().await);
        }

        let response: OpenAiResponse = response.json().await?;

        let message = response
            .choices
            .into_iter()
            .next()
            .context("reply without choices")?
            .message;

        Ok(Completion {
            content: message.content.unwrap_or_default(),
            tool_calls: message.tool_calls.into_iter().map(ToolCall::from).collect(),
            total_tokens: response.usage.total_tokens,
        })
    }
}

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

// TODO: verificare corretta gestione di tool_cal_id
fn to_openai(m: &Message) -> OpenAiMessage {
    let (role, tool_calls, tool_call_id) = match m {
        Message::System { .. } => ("system", vec![], None),
        Message::User { .. } => ("user", vec![], None),

        Message::Assistant { tool_calls, .. } => (
            "assistant",
            tool_calls.iter().map(OpenaiToolCall::from).collect(),
            None,
        ),

        Message::Tool { tool_call_id, .. } => ("tool", vec![], Some(tool_call_id.clone())),
    };

    OpenAiMessage {
        role: role.to_string(),
        content: Some(m.content().to_string()),
        tool_calls,
        tool_call_id,
    }
}
