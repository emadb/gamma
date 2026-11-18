use std::fs;

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::tools::TypedTool;

#[derive(Deserialize, JsonSchema)]
pub struct EditArgs {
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
impl TypedTool for Edit {
    const NAME: &'static str = "edit_files";
    const DESCRIPTION: &'static str = "Replaces an exact snippet of text in a file with a new snippet. `old_text` must be unique in the file.";
    type Args = EditArgs;

    async fn run(&self, args: EditArgs) -> anyhow::Result<String> {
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
