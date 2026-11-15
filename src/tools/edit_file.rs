use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use std::fs;

use crate::tools::Tool;

#[derive(Deserialize, JsonSchema)]
struct EditArgs {
    file: String,
    old_text: String,
    new_text: String,
}

pub struct Edit {}

impl Edit {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for Edit {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Tool for Edit {
    fn name(&self) -> &'static str {
        "edit_files"
    }

    fn description(&self) -> &'static str {
        "Replaces an exact snippet of text in a file with a new snippet. `old_text` must be unique in the file."
    }

    fn schema(&self) -> serde_json::Value {
        schemars::schema_for!(EditArgs).to_value()
    }

    async fn execute(&self, args: &str) -> anyhow::Result<String> {
        let args: EditArgs = serde_json::from_str(args)?;

        let content: std::io::Result<String> = fs::read_to_string(&args.file);
        if let Err(err) = content {
            anyhow::bail!("Error while reading file {}: {}", args.file, err);
        }

        let content = content.unwrap();

        let occurrences = content.matches(&args.old_text).count();

        match occurrences {
            0 => anyhow::bail!(
                "Error: `{}` not found in target file. Ensure exact indentation and character matching.",
                args.old_text
            ),
            1 => {
                let updated = content.replacen(&args.old_text, &args.new_text, 1);
                fs::write(&args.file, updated)?;
                Ok(format!("Successfully edited {}", args.file))
            }
            n => anyhow::bail!(
                "Error: `old_text` matched {} times. Include additional surrounding lines to make the match unique.",
                n
            ),
        }
    }
}
