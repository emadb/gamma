use crate::message::Message;

pub struct Context {
    history: Vec<Message>,
}

impl Context {
    pub fn new() -> Self {
        Context {
            history: Vec::new(),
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
        self.push_user(summary);
    }
}
