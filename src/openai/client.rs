use anyhow::{Context, bail};
use async_trait::async_trait;

use crate::{
    message::{Completion, Message, ToolCall, Usage}, openai::{ChatRequest, OpenAiMessage, OpenAiResponse, openai_tool::OpenaiToolCall}, tools::ToolSpec,
};

pub struct Client {
    http_client: reqwest::Client,
    base_url: String,
}

impl Client {
    pub fn new(base_url: &str) -> Self {
        Self {
            http_client: reqwest::Client::new(),
            base_url: base_url.to_string(),
        }
    }

}

#[async_trait]
impl crate::Llm for Client {
    async fn send(
        &self,
        messages: &[Message],
        tools: &[ToolSpec],
    ) -> anyhow::Result<Completion> {
        let body = ChatRequest {
            model: String::from("gemma4"),
            messages: messages.iter().map(to_openai).collect(),
            stream: false,
            tools: tools_json(tools),
        };

        let response = self
            .http_client
            .post(format!("{}chat/completions", self.base_url))
            .json(&body)
            .send()
            .await?;

        if !response.status().is_success() {
            bail!("Server error.")
        }

        let response: OpenAiResponse = response.json::<OpenAiResponse>().await?;

        let message = response
            .choices
            .into_iter()
            .next()
            .context("risposta senza choices")?
            .message;

        let chat_response = Message::Assistant {
            content: message.content.unwrap_or_default(),
            tool_calls: message.tool_calls.into_iter().map(ToolCall::from).collect(),
        };

        let completion = Completion{
            message: chat_response,
            usage: Usage{
                // prompt_tokens: response.usage.prompt_tokens,
                // completion_tokens: response.usage.completion_tokens,
                total_tokens: response.usage.total_tokens,
            }
        };

        Ok(completion)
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
