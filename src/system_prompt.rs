use std::path::Path;

use crate::skills::{SkillSpec, load_skills};

const INSTRUCTION_FILE: &str = "AGENTS.md";

pub fn build_system_prompt(system_prompt: &str, root: &Path) -> String {
    let skills = load_skills(&root.join(".gamma/skills"));

    let mut prompt = match std::fs::read_to_string(root.join(INSTRUCTION_FILE)) {
        Ok(instructions) => format!(
            "{system_prompt}\n\n\
            # Project instructions ({INSTRUCTION_FILE})\n\n\
            {instructions}\n\n"
        ),
        _ => system_prompt.to_string(),
    };

    if let Some(skills) = build_skills_prompt(&skills) {
        prompt.push_str("\n\n");
        prompt.push_str(&skills);
    }

    prompt
}

fn build_skills_prompt(skills: &[SkillSpec]) -> Option<String> {
    if skills.is_empty() {
        return None;
    }

    let mut prompt = String::from(
        "# Skills\n\n\
         The following skills contain instructions for specific tasks. \
         When a task matches a skill's description, read its SKILL.md with the read_file tool \
         before starting, and follow its instructions. \
         Files mentioned in a skill are relative to the skill's directory.\n\n",
    );

    for skill in skills {
        prompt.push_str(&format!(
            "- {}: {} (file: {})\n",
            skill.name,
            skill.description,
            skill.path.display()
        ));
    }

    Some(prompt)
}
