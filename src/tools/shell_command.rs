use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, bail};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::tools::TypedTool;

#[derive(Deserialize, JsonSchema)]
pub struct ShellCommandArgs {
    /// The command to run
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
impl TypedTool for ShellCommand {
    const NAME: &'static str = "shell_command";
    const DESCRIPTION: &'static str = "Execute a shell command with specified arguments";
    const READ_ONLY: bool = false;
    type Args = ShellCommandArgs;

    async fn run(&self, args: ShellCommandArgs) -> anyhow::Result<String> {
        let child = tokio::process::Command::new("sh")
            .arg("-c")
            .arg(args.command)
            .current_dir(".")
            .env("PAGER", "cat")
            .env("GIT_PAGER", "cat")
            .env("GIT_EDITOR", "true")
            .env("TERM", "dumb")
            .env("NO_COLOR", "1")
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;

        let limit = Duration::from_secs(60);
        let pid = child.id();

        let output = match tokio::time::timeout(limit, child.wait_with_output()).await {
            Ok(result) => result.context("failed to wait for the command")?,
            Err(_) => {
                if let Some(pid) = pid {
                    let _ = std::process::Command::new("kill")
                        .args(["-KILL", &format!("-{pid}")])
                        .status();
                }
                bail!("command timed out after {}s", limit.as_secs())
            },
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
