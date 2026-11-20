use std::{fs, path::PathBuf};

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::tools::{TypedTool, resolve};

#[derive(Deserialize, JsonSchema)]
pub struct EditArgs {
    /// Path of the file to edit, relative to the project root.
    path: String,
    /// Exact text to replace, copied from read_file output WITHOUT the line-number prefix.
    old_text: String,
    /// Replacement text. Must differ from old_text.
    new_text: String,
}

pub struct EditFile {
    root: PathBuf,
}

impl EditFile {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

#[async_trait]
impl TypedTool for EditFile {
    const NAME: &'static str = "edit_files";
    const DESCRIPTION: &'static str = "Replaces an exact snippet of text in a file with a new snippet. `old_text` must be unique in the file.";
    const READ_ONLY: bool = false;
    type Args = EditArgs;

    async fn run(&self, args: EditArgs) -> anyhow::Result<String> {
        let target = resolve(&self.root, &args.path)?;
        let content: std::io::Result<String> = fs::read_to_string(&target);
        if let Err(err) = content {
            anyhow::bail!("Error while reading file {}: {}", args.path, err);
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
                fs::write(&target, updated)?;
                Ok(format!("Successfully edited {}", args.path))
            }
            n => anyhow::bail!(
                "Error: `old_text` matched {} times. Include additional surrounding lines to make the match unique.",
                n
            ),
        }
    }
}
