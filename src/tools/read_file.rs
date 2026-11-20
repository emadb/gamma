use std::fs;
use std::path::PathBuf;

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::tools::{TypedTool, resolve};

const MAX_LINES: usize = 2000;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadFileArgs {
    /// The name of the file to read relative to the project root.
    path: String,
    /// The line from which to start reading.
    offset: Option<usize>,
    /// Max number of lines to read.
    limit: Option<usize>,
}

pub struct ReadFile {
    dir: PathBuf,
}

impl ReadFile {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }
}

#[async_trait]
impl TypedTool for ReadFile {
    const NAME: &'static str = "read_file";
    const DESCRIPTION: &'static str =
        "Read the content of a file. Output is list of numbered lines capped to 2000.";
    const READ_ONLY: bool = true;
    type Args = ReadFileArgs;

    async fn run(&self, args: ReadFileArgs) -> anyhow::Result<String> {
        let file_name = resolve(&self.dir, &args.path)?;
        if file_name.is_dir() {
            anyhow::bail!("'{}' is a directory", file_name.display())
        }

        let content: std::io::Result<String> = fs::read_to_string(&file_name);
        if let Err(err) = content {
            anyhow::bail!("Error while reading file {}: {}", file_name.display(), err);
        }

        let lines = content.unwrap();
        let offset = args.offset.unwrap_or(1).max(1);
        let limit = args.limit.unwrap_or(MAX_LINES).min(MAX_LINES);
        let mut string_line: Vec<String> = lines
            .lines()
            .enumerate()
            .skip(offset - 1)
            .take(limit)
            .map(|(n, l)| format!("{:>5}\t{l}", n + 1))
            .collect();

        let line_count = lines.lines().count();
        let last = offset - 1 + string_line.len();
        if last < line_count {
            string_line.push(format!(
                "[Showing lines {offset}-{last} of {line_count}. Use offset={} to continue.]",
                last + 1
            ));
        }

        Ok(string_line.join("\n"))
    }
}
