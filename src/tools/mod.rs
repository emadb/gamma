use async_trait::async_trait;

pub mod ls;
pub mod read_file;
pub mod registry;
pub mod write_file;
pub mod grep;
pub mod shell_command;
pub mod edit_file;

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
}
