use anyhow::Context;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum Message {
    System{content: String},
    User{content: String},
    Assistant{
        content: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tool_calls: Vec<ToolCall>,
    },
    Tool {
        tool_call_id: String,
        content: String,
    },
}


impl Message{
    pub fn content(&self) -> &str {
        match self {
            Message::System { content } => content,
            Message::User { content } => content,
            Message::Assistant { content, tool_calls } => content,
            Message::Tool { content, tool_call_id } => content,
        }
    }
}
// TODO: sono troppo accoppiati alla forma delle API di OpenAI

 #[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

impl ToolCall {
    pub fn parse_arguments<T: DeserializeOwned>(&self) -> anyhow::Result<T> {
        serde_json::from_str(&self.arguments)
            .context(format!("argomenti non validi per il tool '{}'", self.name))
    }
}