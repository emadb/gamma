use crate::{
    llm::Llm,
    message::{Completion, Message},
};

pub struct Agent {
    system_prompt: String,
    llm: Box<dyn Llm>,
}

impl Agent {
    pub fn new(llm: Box<dyn Llm>, system_prompt: &str) -> Self {
        Self {
            system_prompt: system_prompt.to_string(),
            llm,
        }
    }

    pub async fn chat(&self, prompt: &str) -> anyhow::Result<String> {
        let messages = [
            Message::System {
                content: self.system_prompt.clone(),
            },
            Message::User {
                content: prompt.to_string(),
            },
        ];

        let Completion { content } = self.llm.send(&messages).await?;

        Ok(content)
    }
}
