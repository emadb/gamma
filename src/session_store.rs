use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Context;

use crate::Message;

const SESSIONS_DIR: &str = ".gamma/sessions";

pub struct SessionStore {
    path: PathBuf,
}

impl SessionStore {
    pub fn new() -> Self {
        std::fs::create_dir_all(SESSIONS_DIR).unwrap();
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let path = Path::new(SESSIONS_DIR).join(format!("session-{timestamp}.json"));

        Self { path }
    }

    pub fn save(&self, history: &[Message]) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(history)?;
        std::fs::write(&self.path, json)?;
        Ok(())
    }

    pub fn load() -> anyhow::Result<Option<(String, Vec<Message>)>> {
        let Some(path) = latest_session()? else {
            return Ok(None);
        };
        let content = std::fs::read_to_string(&path)?;
        let history: Vec<Message> = serde_json::from_str(&content)?;
        Ok(Some((path.to_string_lossy().into_owned(), history)))
    }
}

impl Default for SessionStore {
    fn default() -> Self {
        Self::new()
    }
}

fn latest_session() -> anyhow::Result<Option<PathBuf>> {
    let entries = match std::fs::read_dir(SESSIONS_DIR) {
        Ok(entries) => entries,
        Err(e) => return Err(e).with_context(|| format!("cannot read {SESSIONS_DIR}")),
    };

    let latest = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .max();

    Ok(latest)
}
