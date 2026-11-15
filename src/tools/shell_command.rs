use anyhow::{Context, bail};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use std::process::Stdio;
use std::time::Duration;

use crate::tools::Tool;

#[derive(Deserialize, JsonSchema)]
struct ShellCommandArgs {
    command: String,
}

pub struct ShellCommand {}

impl ShellCommand {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for ShellCommand {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Tool for ShellCommand {
    fn name(&self) -> &'static str {
        "shell_command"
    }

    fn description(&self) -> &'static str {
        "Execute a shell command with specified arguments"
    }

    fn schema(&self) -> serde_json::Value {
        schemars::schema_for!(ShellCommandArgs).to_value()
    }

    async fn execute(&self, args: &str) -> anyhow::Result<String> {
        let args: ShellCommandArgs = serde_json::from_str(args)?;

        let child = tokio::process::Command::new("sh")
            .arg("-c")
            .arg(args.command)
            .current_dir(".")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;

        let limit = Duration::from_secs(60);

        let output = match tokio::time::timeout(limit, child.wait_with_output()).await {
            Ok(result) => result.context("failed to wait for the command")?,
            Err(_) => bail!("command timed out after {}s", limit.as_secs()),
        };

        Ok(format_output(&output))
    }
}

fn format_output(output: &std::process::Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    format!(
        "{}\n\nstdout:\n{stdout}\n\nstderr:\n{stderr}",
        output.status
    )
}
