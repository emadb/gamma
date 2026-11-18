use crate::message::Message;

pub struct Context {
    history: Vec<Message>,
    system_prompt: String,
}

impl Context {
    pub fn new(system_prompt: &str) -> Self {
        let system_prompt = system_prompt.to_string();
        Context {
            history: vec![Message::System {
                content: system_prompt.clone(),
            }],
            system_prompt,
        }
    }

    pub fn len(&self) -> usize {
        self.history.len()
    }
    pub fn truncate(&mut self, size: usize) {
        self.history.truncate(size);
    }

    pub fn messages(&self) -> &[Message] {
        &self.history
    }

    pub fn push_system(&mut self) {
        self.history.push(Message::System {
            content: self.system_prompt.clone(),
        });
    }

    pub fn push_user(&mut self, prompt: &str) {
        self.history.push(Message::User {
            content: prompt.to_string(),
        });
    }

    pub fn push_assistant(&mut self, content: String) {
        self.history.push(Message::Assistant { content });
    }

    pub fn reset(&mut self, summary: &str) {
        self.history.clear();
        self.push_system();
        self.push_user(summary);
    }
}
