use anyhow::{Context, bail};
use async_trait::async_trait;

use crate::{
    llm::Llm,
    message::{Completion, Message},
    openai::{ChatRequest, OpenAiMessage, OpenAiResponse},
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
    async fn send(&self, messages: &[Message]) -> anyhow::Result<Completion> {
        let body = ChatRequest {
            model: self.model.clone(),
            messages: messages.iter().map(to_openai).collect(),
            stream: false,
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
        })
    }
}

fn to_openai(m: &Message) -> OpenAiMessage {
    let role = match m {
        Message::System { .. } => "system",
        Message::User { .. } => "user",
        Message::Assistant { .. } => "assistant",
    };

    OpenAiMessage {
        role: role.to_string(),
        content: Some(m.content().to_string()),
    }
}
