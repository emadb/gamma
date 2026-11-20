use anyhow::bail;
use async_trait::async_trait;
use reqwest_sse::EventSource;
use tokio_stream::StreamExt;

use crate::{
    llm::Llm,
    message::{Completion, Message, ToolCall},
    openai::{ChatRequest, Chunk, OpenAiMessage, ToolCallDelta, openai_tool::OpenaiToolCall},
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
    async fn send(
        &self,
        messages: &[Message],
        tools: &[ToolSpec],
        on_token: &(dyn for<'a> Fn(&'a str) + Sync),
    ) -> anyhow::Result<Completion> {
        let body = ChatRequest {
            model: self.model.clone(),
            messages: messages.iter().map(to_openai).collect(),
            stream: true,
            stream_options: serde_json::json!({ "include_usage": true }),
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

        let mut events = response.events().await?;

        let mut completion = Completion {
            content: String::new(),
            tool_calls: vec![],
            total_tokens: None,
        };

        while let Some(event) = events.next().await {
            let data = event?.data;
            if data == "[DONE]" {
                break;
            }

            let chunk: Chunk = serde_json::from_str(&data)?;

            if let Some(usage) = chunk.usage {
                completion.total_tokens = Some(usage.total_tokens);
            }

            for choice in chunk.choices {
                if let Some(token) = choice.delta.content {
                    on_token(token.as_str());
                    completion.content.push_str(&token);
                }

                for delta in choice.delta.tool_calls {
                    merge_tool_call(&mut completion.tool_calls, delta);
                }
            }
        }

        Ok(completion)
    }
}

fn merge_tool_call(calls: &mut Vec<ToolCall>, delta: ToolCallDelta) {
    if delta.index == calls.len() {
        calls.push(ToolCall {
            id: String::new(),
            name: String::new(),
            arguments: String::new(),
        });
    }

    let call = &mut calls[delta.index];

    if let Some(id) = delta.id {
        call.id = id;
    }
    if let Some(name) = delta.function.name {
        call.name = name;
    }
    if let Some(arguments) = delta.function.arguments {
        call.arguments.push_str(&arguments);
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
