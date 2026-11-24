mod edit_file;
mod grep;
mod ls;
mod read_file;
mod registry;
mod shell_command;
mod web_fetch;
mod write_file;

use std::path::{Component, Path, PathBuf};

pub use edit_file::EditFile;
pub use grep::Grep;
pub use ls::Ls;
pub use read_file::ReadFile;
pub use registry::{ToolRegistry, ToolSpec};
pub use shell_command::ShellCommand;
pub use web_fetch::WebFetch;
pub use write_file::WriteFile;

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::de::DeserializeOwned;

#[async_trait]
pub trait TypedTool: Send + Sync {
    const NAME: &'static str;
    const DESCRIPTION: &'static str;
    const READ_ONLY: bool;
    type Args: DeserializeOwned + JsonSchema + Send;

    async fn run(&self, args: Self::Args) -> anyhow::Result<String>;
}

#[async_trait]
impl<T: TypedTool> Tool for T {
    fn name(&self) -> &'static str {
        T::NAME
    }
    fn description(&self) -> &'static str {
        T::DESCRIPTION
    }
    fn is_read_only(&self) -> bool {
        T::READ_ONLY
    }
    fn schema(&self) -> serde_json::Value {
        let mut schema = schemars::schema_for!(T::Args).to_value();
        if let Some(obj) = schema.as_object_mut() {
            obj.remove("$schema");
            obj.remove("title");
        }
        schema
    }

    async fn execute(&self, args: &str) -> anyhow::Result<String> {
        let parsed = serde_json::from_str(args).map_err(|e| {
            anyhow::anyhow!(
                "Invalid arguments for tool `{}`: {e}.\nReceived: {args}\nExpected schema: {}",
                T::NAME,
                self.schema()
            )
        })?;
        self.run(parsed).await
    }
}

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn schema(&self) -> serde_json::Value;
    fn is_read_only(&self) -> bool;
    async fn execute(&self, args: &str) -> anyhow::Result<String>;
}

pub struct ToolResult {
    pub id: String,
    pub content: String,
}

pub fn resolve(root: &Path, path: &str) -> anyhow::Result<PathBuf> {
    let mut out = PathBuf::new();
    for part in root.join(path).components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }

    anyhow::ensure!(
        out.starts_with(root),
        "'{path}' is outside the project directory"
    );
    Ok(out)
}
