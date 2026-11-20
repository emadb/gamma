use std::fs;
use std::path::PathBuf;

use anyhow::Context;
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::tools::{TypedTool, resolve};

#[derive(Deserialize, JsonSchema)]
pub struct WriteFileArgs {
    /// The file name to write toi
    path: String,
    /// The content of the file that will be written
    content: String,
}

pub struct WriteFile {
    root: PathBuf,
}

impl WriteFile {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

#[async_trait]
impl TypedTool for WriteFile {
    const NAME: &'static str = "write_file";
    const DESCRIPTION: &'static str = "Write content to a new file or an existing file. The content will be completely write inside the file. Any existing content will be overwritten.";
    const READ_ONLY: bool = false;
    type Args = WriteFileArgs;

    async fn run(&self, args: WriteFileArgs) -> anyhow::Result<String> {
        let target = resolve(&self.root, &args.path)?;
        if target.is_dir() {
            anyhow::bail!("'{}' is a directory", args.path);
        }

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let target_exists = target.exists();

        fs::write(&target, &args.content)
            .with_context(|| format!("cannot write '{}'", args.path))?;
        let verb = if target_exists {
            "Overwrote"
        } else {
            "Created"
        };
        Ok(format!(
            "{verb} {} ({} lines)",
            args.path,
            args.content.lines().count()
        ))
    }
}
