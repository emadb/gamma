use crate::message::Message;

pub struct Context{
    history: Vec<Message>
}

impl Context {
    pub fn new(system_prompt: &str) -> Self {
        Context {
            history: vec![Message::System { content: system_prompt.to_string() }]
        }
    }

    pub fn messages(&self) -> &[Message] {
        &self.history
    }

    pub fn push_user(&mut self, prompt: String  ) {
        self.history.push(Message::User { content: prompt});
    }
}