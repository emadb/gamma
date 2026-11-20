use std::path::PathBuf;

use anyhow::Context;
use async_trait::async_trait;
use grep::{
    regex::RegexMatcher,
    searcher::{BinaryDetection, SearcherBuilder, sinks::UTF8},
};
use ignore::WalkBuilder;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::tools::{TypedTool, resolve};

const MAX_MATCHES: usize = 200;

#[derive(Deserialize, JsonSchema)]
pub struct GrepArgs {
    /// The path of the file relative to the project root.
    path: Option<String>,
    /// The regular expression to use to find the string.
    pattern: String,
}

pub struct Grep {
    root: PathBuf,
}

impl Grep {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

#[async_trait]
impl TypedTool for Grep {
    const NAME: &'static str = "grep";
    const DESCRIPTION: &'static str = "Search for a specific string or regular expression within files. Use this tool to find where a variable, function, or class is defined or used across the codebase. You can provide a directory path to narrow down the search. If no path is provided, it searches the entire project.";
    const READ_ONLY: bool = true;
    type Args = GrepArgs;

    async fn run(&self, args: GrepArgs) -> anyhow::Result<String> {
        let path = resolve(&self.root, args.path.as_deref().unwrap_or("."))?;
        search(&args.pattern, &path, &self.root)
    }
}

// taken from https://github.com/BurntSushi/ripgrep/blob/master/crates/grep/examples/simplegrep.rs
fn search(pattern: &str, path: &PathBuf, root: &PathBuf) -> anyhow::Result<String> {
    let matcher = RegexMatcher::new_line_matcher(pattern)
        .with_context(|| format!("invalid regex: {pattern}"))?;

    let mut searcher = SearcherBuilder::new()
        .binary_detection(BinaryDetection::quit(b'\x00'))
        .line_number(true)
        .build();

    let mut results = String::new();
    let mut count = 0;

    for entry in WalkBuilder::new(path).build() {
        let Ok(entry) = entry else { continue };

        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }

        let file = entry.path();
        let _ = searcher.search_path(
            &matcher,
            file,
            UTF8(|line_number, line| {
                results.push_str(&format!(
                    "{}:{line_number}:{line}",
                    file.strip_prefix(root).unwrap_or(file).display()
                ));
                count += 1;
                Ok(count < MAX_MATCHES)
            }),
        );

        if count >= MAX_MATCHES {
            results.push_str(&format!(
                "[stopped after {MAX_MATCHES} matches: refine the pattern]\n"
            ));
            break;
        }
    }

    if results.is_empty() {
        results.push_str("No matches found.");
    }

    Ok(results)
}
