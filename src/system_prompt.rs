use std::path::Path;

const INSTRUCTION_FILE: &str = "AGENTS.md";

pub fn build_system_prompt(system_prompt: &str, root: &Path) -> String {
    match std::fs::read_to_string(root.join(INSTRUCTION_FILE)) {
        Ok(instructions) => format!(
            "{system_prompt}\n\n\
            # Project instructions ({INSTRUCTION_FILE})\n\n\
            {instructions}\n\n"
        ),
        _ => system_prompt.to_string(),
    }
}
