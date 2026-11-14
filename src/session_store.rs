use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::Message;

const SESSIONS_DIR: &str = ".gamma/sessions";

pub struct SessionStore {
    path: PathBuf,
}

impl SessionStore {
    pub fn new() -> Self {
        std::fs::create_dir_all(SESSIONS_DIR).unwrap();
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let path = Path::new(SESSIONS_DIR).join(format!("session-{timestamp}.json"));

        Self { path }
    }

    pub fn save(&self, history: &[Message]) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(history)?;
        std::fs::write(&self.path, json)?;
        Ok(())
    }
}