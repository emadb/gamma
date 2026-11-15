use async_trait::async_trait;

mod registry;

mod edit_file;
mod grep;
mod ls;
mod read_file;
mod shell_command;
mod write_file;

pub use edit_file::Edit;
pub use grep::Grep;
pub use ls::Ls;
pub use read_file::ReadFile;
pub use registry::ToolRegistry;
pub use registry::ToolSpec;
pub use shell_command::ShellCommand;
pub use write_file::WriteFile;

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn schema(&self) -> serde_json::Value;
    async fn execute(&self, args: &str) -> anyhow::Result<String>;
}

pub struct ToolResult {
    pub id: String,
    pub content: String,
}
