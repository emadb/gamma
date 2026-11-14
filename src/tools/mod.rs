use async_trait::async_trait;

mod registry;

mod ls;
mod read_file;
mod write_file;
mod grep;
mod shell_command;
mod edit_file;

pub use registry::ToolRegistry;
pub use registry::ToolSpec;
pub use ls::Ls;
pub use read_file::ReadFile;
pub use write_file::WriteFile;
pub use grep::Grep;
pub use shell_command::ShellCommand;
pub use edit_file::Edit;

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn schema(&self) -> serde_json::Value;
    async fn execute(&self, args: &String) -> anyhow::Result<String>;
}

pub struct ToolResult {
    pub id: String,
    pub content: String,
}
