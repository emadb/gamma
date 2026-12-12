pub struct Completion {
    pub content: String,
}

#[derive(Debug, Clone)]
pub enum Message {
    User { content: String },
    Assistant { content: String },
}

impl Message {
    pub fn content(&self) -> &str {
        match self {
            Self::User { content } | Self::Assistant { content } => content,
        }
    }
}
