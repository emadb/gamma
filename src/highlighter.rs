use std::borrow::Cow;
use std::path::PathBuf;

use crossterm::style::Stylize;
use rustyline::completion::Completer;
use rustyline::highlight::{CmdKind, Highlighter};
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::{Context, Helper};

const COMMANDS: &[&str] = &[
    "/help",
    "/compact",
    "/resume",
    "/resume latest",
    "/sessions",
    "/tools",
    "/tools expand",
    "/tools collapse",
    "/skill",
    "/yolo on",
    "/yolo off",
    "/quit",
];

pub struct PromptHelper {
    cwd: PathBuf,
    skills: Vec<String>,
}

impl PromptHelper {
    pub fn new(cwd: PathBuf, skills: Vec<String>) -> Self {
        Self { cwd, skills }
    }

    pub fn candidates(&self, line: &str, pos: usize) -> (usize, Vec<String>) {
        let Some(before) = line.get(..pos) else {
            return (pos, vec![]);
        };
        if before.starts_with('/') && !before.starts_with("/skill ") {
            return (
                0,
                COMMANDS
                    .iter()
                    .filter(|c| c.starts_with(before))
                    .map(|c| (*c).to_string())
                    .collect(),
            );
        }
        if let Some(name) = before.strip_prefix("/skill ")
            && !name.contains(char::is_whitespace)
        {
            return (
                7,
                self.skills
                    .iter()
                    .filter(|s| s.starts_with(name))
                    .cloned()
                    .collect(),
            );
        }
        let start = before
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_whitespace())
            .map_or(0, |(i, c)| i + c.len_utf8());
        let Some(query) = before[start..].strip_prefix('@') else {
            return (pos, vec![]);
        };
        let query = query.to_lowercase();
        let mut paths = Vec::new();
        for entry in ignore::WalkBuilder::new(&self.cwd).hidden(true).build() {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    eprintln!("File completion: {error}");
                    continue;
                }
            };
            if !entry.file_type().is_some_and(|t| t.is_file()) {
                continue;
            }
            let Ok(relative) = entry.path().strip_prefix(&self.cwd) else {
                continue;
            };
            let Some(path) = relative.to_str() else {
                continue;
            };
            if path.chars().any(char::is_whitespace) {
                continue;
            }
            let mut chars = path.chars().flat_map(char::to_lowercase);
            if query.chars().all(|c| chars.by_ref().any(|p| p == c)) {
                paths.push(path.to_string());
            }
        }
        paths.sort();
        paths.truncate(100);
        (start, paths)
    }
}

impl Highlighter for PromptHelper {
    fn highlight_prompt<'b, 's: 'b, 'p: 'b>(
        &'s self,
        prompt: &'p str,
        _default: bool,
    ) -> Cow<'b, str> {
        Cow::Owned(prompt.cyan().bold().to_string())
    }

    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        Cow::Owned(line.green().to_string())
    }

    fn highlight_char(&self, _line: &str, _pos: usize, kind: CmdKind) -> bool {
        kind != CmdKind::MoveCursor
    }
}

impl Completer for PromptHelper {
    type Candidate = String;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<String>)> {
        Ok(self.candidates(line, pos))
    }
}

impl Hinter for PromptHelper {
    type Hint = String;
}

impl Validator for PromptHelper {}

impl Helper for PromptHelper {}
