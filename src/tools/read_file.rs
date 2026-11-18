use std::fs;
use std::path::PathBuf;

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::tools::TypedTool;

const MAX_LINES: usize = 2000;

#[derive(Deserialize, JsonSchema)]
pub struct ReadFileArgs {
    #[serde()]
    file_name: String,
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
    type Args = ReadFileArgs;

    async fn run(&self, args: ReadFileArgs) -> anyhow::Result<String> {
        let file_name = self.dir.join(&args.file_name);
        if file_name.is_dir() {
            anyhow::bail!("'{}' is a directory", file_name.display())
        }

        let content: std::io::Result<String> = fs::read_to_string(&file_name);
        if let Err(err) = content {
            anyhow::bail!("Error while reading file {}: {}", file_name.display(), err);
        }

        let lines = content.unwrap();

        let mut string_line: Vec<String> = lines
            .lines()
            .enumerate()
            .take(MAX_LINES)
            .map(|(n, l)| format!("{:>5}\t{l}", n + 1))
            .collect();

        let line_count = lines.lines().count();
        if line_count > MAX_LINES {
            string_line.push(format!("[...more {} lines...]", line_count - MAX_LINES));
        }

        Ok(string_line.join("\n"))
    }
}
