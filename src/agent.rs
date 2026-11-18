use crate::{
    llm::Llm,
    message::{Completion, Message},
};

pub struct Agent {
    llm: Box<dyn Llm>,
}

impl Agent {
    pub fn new(llm: Box<dyn Llm>) -> Self {
        Self { llm }
    }

    pub async fn chat(&self, prompt: &str) -> anyhow::Result<String> {
        let messages = [Message::User {
            content: prompt.to_string(),
        }];

        let Completion { content } = self.llm.send(&messages).await?;

        Ok(content)
    }
}
