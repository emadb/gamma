use std::path::Path;

use crate::skills::{SkillSpec, load_skills};

const INSTRUCTION_FILE: &str = "AGENTS.md";

pub fn build_system_prompt(system_prompt: &str, root: &Path) -> String {
    let env = environment(root);
    let skills = load_skills(&root.join(".gamma/skills"));

    let mut prompt = format!("{system_prompt}\n\n{env}");
    if let Ok(instructions) = std::fs::read_to_string(root.join(INSTRUCTION_FILE)) {
        prompt.push_str(&format!(
            "\n\n# Project instructions ({INSTRUCTION_FILE})\n\n{instructions}\n\n"
        ));
    }

    if let Some(skills) = build_skills_prompt(&skills) {
        prompt.push_str("\n\n");
        prompt.push_str(&skills);
    }

    prompt
}

fn environment(root: &Path) -> String {
    let run = |cmd: &str, args: &[&str]| -> Option<String> {
        let out = std::process::Command::new(cmd)
            .args(args)
            .current_dir(root)
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };

    let date = run("date", &["+%Y-%m-%d"]).unwrap_or_default();
    let branch = run("git", &["branch", "--show-current"]);
    let changed = run("git", &["status", "--short"]).map(|s| s.lines().count());

    let git = match (branch, changed) {
        (Some(b), Some(n)) => format!("yes, branch `{b}`, {n} changed files"),
        _ => "no".to_string(),
    };

    format!(
        "# Environment\n- Working directory: {}\n- Platform: {} ({})\n- Date: {date}\n- Git repository: {git}\n",
        root.display(),
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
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
