use std::collections::HashMap;

use crate::{context::Context, message::Message, openai_client::OpenaiClient, tools::{Tool, registry::ToolRegistry}};

pub struct Agent {
    context: Context,
    client: OpenaiClient,
    tools: ToolRegistry
}

impl Agent {

    pub fn new(base_url: &str, system_prompt: &str, tools: ToolRegistry) -> Self {
        println!("BASE: {}", base_url);
        Self{
            context: Context::new(&system_prompt),
            client: OpenaiClient::new(&base_url),
            tools: tools
        }
    }


    pub async fn chat(&mut self, prompt: &str) -> anyhow::Result<Message> {
        self.context.push_user(prompt);
        self.client.send(self.context.messages(), self.tools.specs()).await
    }
}
