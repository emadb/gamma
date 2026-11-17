use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Context;

use crate::message::Message;

pub struct SessionStore {
    dir: PathBuf,
    path: PathBuf,
}

impl SessionStore {
    pub fn new(dir: &Path) -> anyhow::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let path = dir.join(format!("session-{timestamp}.json"));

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
        let Some(path) = latest_session(&self.dir)? else {
            return Ok(None);
        };
        let content = std::fs::read_to_string(&path)?;
        let history: Vec<Message> = serde_json::from_str(&content)?;
        Ok(Some((path.to_string_lossy().into_owned(), history)))
    }
}

fn latest_session(dir: &Path) -> anyhow::Result<Option<PathBuf>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => return Err(e).with_context(|| format!("cannot read {}", dir.display())),
    };

    let latest = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .max();

    Ok(latest)
}
