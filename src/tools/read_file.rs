use crate::tools::Tool;
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

const MAX_LINES: usize = 2000;

#[derive(Deserialize, JsonSchema)]
struct ReadFileArgs {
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
impl Tool for ReadFile {
    fn name(&self) -> &'static str {
        "read_file"
    }

    fn description(&self) -> &'static str {
        "Read the content of a file. Output is list of numbered lines capped to 2000."
    }

    fn schema(&self) -> serde_json::Value {
        schemars::schema_for!(ReadFileArgs).to_value()
    }

    async fn execute(&self, args: &str) -> anyhow::Result<String> {
        let args: ReadFileArgs = serde_json::from_str(args)?;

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
