use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Context;

use crate::message::Message;

pub struct SessionStore {
    dir: PathBuf,
    path: PathBuf,
}

pub struct SessionInfo {
    pub id: String,
    pub preview: String,
    pub messages: usize,
}

impl SessionStore {
    pub fn new(dir: &Path) -> anyhow::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?;
        let path = dir.join(format!(
            "session-{}-{:09}-{}.json",
            timestamp.as_secs(),
            timestamp.subsec_nanos(),
            std::process::id()
        ));

        Ok(Self {
            dir: dir.to_path_buf(),
            path,
        })
    }

    pub fn save(&self, history: &[Message]) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(history)?;
        std::fs::write(&self.path, json)?;
        Ok(())
    }

    pub fn load(&self) -> anyhow::Result<Option<(String, Vec<Message>)>> {
        let Some(path) = self.paths()?.into_iter().next() else {
            return Ok(None);
        };
        let history = read_history(&path)?;
        Ok(Some((path.to_string_lossy().into_owned(), history)))
    }

    pub fn list(&self) -> anyhow::Result<Vec<SessionInfo>> {
        self.paths()?
            .iter()
            .map(|path| {
                let history = read_history(path)?;
                let preview = history
                    .iter()
                    .find_map(|message| {
                        if let Message::User { content } = message {
                            Some(content.split_whitespace().collect::<Vec<_>>().join(" "))
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| "(no user prompt)".to_string());
                Ok(SessionInfo {
                    id: path
                        .file_stem()
                        .expect("session file stem")
                        .to_string_lossy()
                        .into_owned(),
                    preview: preview.chars().take(80).collect(),
                    messages: history.len(),
                })
            })
            .collect()
    }

    pub fn load_id(&self, id: &str) -> anyhow::Result<Vec<Message>> {
        let path = self
            .paths()?
            .into_iter()
            .find(|path| path.file_stem().is_some_and(|stem| stem == id))
            .with_context(|| format!("Session not found: {id}"))?;
        read_history(&path)
    }

    fn paths(&self) -> anyhow::Result<Vec<PathBuf>> {
        let mut paths = Vec::new();
        for entry in std::fs::read_dir(&self.dir)
            .with_context(|| format!("cannot read {}", self.dir.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_file()
                && path.extension().is_some_and(|ext| ext == "json")
                && path
                    .file_stem()
                    .is_some_and(|stem| stem.to_string_lossy().starts_with("session-"))
            {
                paths.push(path);
            }
        }
        paths.sort_by(|a, b| b.cmp(a));
        Ok(paths)
    }
}

fn read_history(path: &Path) -> anyhow::Result<Vec<Message>> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("cannot read session {}", path.display()))?;
    serde_json::from_str(&content).with_context(|| format!("invalid session {}", path.display()))
}
