use crate::{context::Context, message::Message, openai_client::OpenaiClient};

pub struct Agent {
    context: Context,
    client: OpenaiClient
}


impl Agent {

    pub fn new(base_url: &str, system_prompt: &str) -> Self {
        Self{
            context: Context::new(&system_prompt),
            client: OpenaiClient::new(&base_url)
        }
    }

    pub async fn chat(&mut self, prompt: &str) -> anyhow::Result<Message> {
        self.context.push_user(prompt);
        self.client.send(self.context.messages()).await
    }
}
