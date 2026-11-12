use async_trait::async_trait;

pub mod ls;
pub mod registry;

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn schema(&self) -> serde_json::Value;
    async fn execute(&self, args: String) -> anyhow::Result<String>;
}

pub struct ToolResult {
    pub id: String,
    pub content: String,
    pub is_error: bool,
}