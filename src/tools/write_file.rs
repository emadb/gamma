use anyhow::Context;
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

use crate::tools::TypedTool;

#[derive(Deserialize, JsonSchema)]
pub struct WriteFileArgs {
    file: String,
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
    const DESCRIPTION: &'static str =  "Write content to a new file or an existing file. The content will be completely write inside the file. Any existing content will be overwritten.";
    type Args = WriteFileArgs;

    async fn run(&self, args: WriteFileArgs) -> anyhow::Result<String> {
        let target = self.root.join(&args.file);
        if target.is_dir() {
            anyhow::bail!("'{}' is a directory", args.file);
        }

        fs::write(&target, &args.content)
            .with_context(|| format!("cannot write '{}'", args.file))?;

        Ok(args.content)
    }
}
