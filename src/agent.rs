use crate::{
    context::Context,
    llm::Llm,
    message::{Completion, Message},
};

const SUMMARY_PROMPT: &str = "\
    Summarize the work done so far in this conversation, so that you can continue \
    the work starting from this summary alone. Include:
    - the goal requested by the user;
    - the decisions made and the reasons behind them;
    - the files read, created or modified, with their full paths;
    - the current state: what works, what doesn't, any errors still open;
    - the remaining steps.
    Do not include file contents: you can read the files again if needed.";

pub struct Agent {
    context: Context,
    llm: Box<dyn Llm>,
}

impl Agent {
    pub fn new(llm: Box<dyn Llm>, system_prompt: &str) -> Self {
        Self {
            context: Context::new(system_prompt),
            llm,
        }
    }

    pub async fn chat(&mut self, prompt: &str) -> anyhow::Result<String> {
        let checkpoint = self.context.len();
        self.context.push_user(prompt);
        let result = self.run_turn().await;
        if result.is_err() {
            self.context.truncate(checkpoint);
        }
        result
    }

    pub async fn compact(&mut self) -> anyhow::Result<()> {
        let mut messages = self.context.messages().to_vec();
        messages.push(Message::User {
            content: SUMMARY_PROMPT.to_string(),
        });
        let completion = self.llm.send(&messages).await?;
        self.context.reset(completion.content.as_str());

        Ok(())
    }

    async fn run_turn(&mut self) -> anyhow::Result<String> {
        let Completion { content } = self.llm.send(self.context.messages()).await?;
        self.context.push_assistant(content.clone());

        Ok(content)
    }
}
