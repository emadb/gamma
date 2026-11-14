use anyhow::Context;
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

use crate::tools::Tool;

#[derive(Deserialize, JsonSchema)]
struct WriteFileArgs {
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
impl Tool for WriteFile {
    fn name(&self) -> &str {
        "write_file"
    }

    fn description(&self) -> &str {
        "Write content to a new file or an existing file. The content will be completely write inside the file. Any existing content will be overwritten."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::to_value(schemars::schema_for!(WriteFileArgs)).unwrap()
    }

    async fn execute(&self, args: &String) -> anyhow::Result<String> {
        let args: WriteFileArgs = serde_json::from_str(args.as_str())?;

        let target = self.root.join(&args.file);
        if target.is_dir() {
            anyhow::bail!(format!("'{}' is a directory", args.file));
        }

        fs::write(&target, &args.content)
            .with_context(|| format!("cannot write '{}'", args.file))?;

        Ok(args.content)
    }
}