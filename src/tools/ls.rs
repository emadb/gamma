use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

use crate::tools::Tool;

const MAX_ENTRIES:usize = 500;

#[derive(Deserialize, JsonSchema)]
struct LsArgs {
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
impl Tool for Ls {
    fn name(&self) -> &str {
        "list_files"
    }

    fn description(&self) -> &str {
        "List files and directories in a path. Output is a tree-like listing with a cap of 500 items on the number of entries."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::to_value(schemars::schema_for!(LsArgs)).unwrap()
    }

    async fn execute(&self, args: &String) -> anyhow::Result<String> {
        let args: LsArgs = serde_json::from_str(args.as_str())?;
        let target = self.root.join(&args.path);
        let entries: Vec<PathBuf> = fs::read_dir(&target)?
            .filter_map(Result::ok)
            .map(|e| e.path().to_path_buf())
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
