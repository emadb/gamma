use serde::{Deserialize, Serialize};

use crate::message::ToolCall;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenaiToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub function: OpenaiFunctionCall,
}

impl From<&ToolCall> for OpenaiToolCall {
    fn from(tc: &ToolCall) -> Self {
        OpenaiToolCall {
            id: tc.id.clone(),
            kind: String::from("function"),
            function: OpenaiFunctionCall {
                name: tc.name.clone(),
                arguments: tc.arguments.clone(),
            },
        }
    }
}

impl From<OpenaiToolCall> for ToolCall {
    fn from(tc: OpenaiToolCall) -> Self {

        ToolCall {
            id: tc.id,
            name: tc.function.name,
            arguments: tc.function.arguments,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenaiFunctionCall {
    pub name: String,
    pub arguments: String,
}
