use std::fs;
use std::path::PathBuf;

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::tools::{TypedTool, resolve};

const MAX_ENTRIES: usize = 500;

#[derive(Deserialize, JsonSchema)]
pub struct LsArgs {
    /// The path of the folder that you have to list
    path: String,
}

pub struct Ls {
    root: PathBuf,
}

impl Ls {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

#[async_trait]
impl TypedTool for Ls {
    const NAME: &'static str = "list_files";
    const DESCRIPTION: &'static str = "List files and directories in a path. Output is a tree-like listing with a cap of 500 items on the number of entries.";
    const READ_ONLY: bool = true;
    type Args = LsArgs;

    async fn run(&self, args: LsArgs) -> anyhow::Result<String> {
        let target = resolve(&self.root, &args.path)?;
        let entries: Vec<PathBuf> = fs::read_dir(&target)?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .collect();

        let cap = entries.len();
        let mut lines: Vec<String> = entries
            .iter()
            .take(MAX_ENTRIES)
            .map(|p| {
                let file = p.strip_prefix(&self.root).unwrap_or(p);
                let icon = if p.is_dir() { "📁" } else { "📄" };
                format!("{icon} {}", file.display())
            })
            .collect();

        lines.insert(0, format!("{} entries\n---", cap));

        if cap > MAX_ENTRIES {
            lines.push(format!("(truncated at {MAX_ENTRIES} entries)"));
        }

        Ok(lines.join("\n"))
    }
}
