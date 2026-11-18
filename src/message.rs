pub struct Completion {
    pub content: String,
}

#[derive(Debug, Clone)]
pub enum Message {
    System { content: String },
    User { content: String },
}

impl Message {
    pub fn content(&self) -> &str {
        match self {
            Self::System { content } | Self::User { content } => content,
        }
    }
}
