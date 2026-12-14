use std::fs;

use gamma::{SKILLS_DIR, build_system_prompt, load_skills};

mod common;
use common::TempDir;

const BASE: &str = "You are a developer";

fn prompt_for(dir: &TempDir) -> String {
    let skills = load_skills(&dir.path().join(SKILLS_DIR));
    build_system_prompt(BASE, dir.path(), &skills)
}

fn write_skill(dir: &TempDir, name: &str, content: &str) {
    let skill_dir = dir.path().join(".gamma/skills").join(name);
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(skill_dir.join("SKILL.md"), content).unwrap();
}

#[test]
fn without_instructions_and_skills_the_prompt_is_base_and_environment() {
    let dir = TempDir::new("prompt-empty");

    let prompt = prompt_for(&dir);

    assert!(prompt.starts_with(BASE), "{prompt}");
    assert!(
        prompt.contains(&format!("- Working directory: {}", dir.path().display())),
        "{prompt}"
    );
    assert!(!prompt.contains("# Project instructions"), "{prompt}");
    assert!(!prompt.contains("# Skills"), "{prompt}");
}

#[test]
fn agents_md_is_appended_to_the_base() {
    let dir = TempDir::new("prompt-agents");
    fs::write(dir.path().join("AGENTS.md"), "Use tabs.").unwrap();

    let prompt = prompt_for(&dir);

    assert!(prompt.starts_with(BASE), "{prompt}");
    assert!(
        prompt.contains("# Project instructions (AGENTS.md)\n\nUse tabs."),
        "{prompt}"
    );
}

#[test]
fn skills_are_listed_with_description_and_path() {
    let dir = TempDir::new("prompt-skills");
    write_skill(
        &dir,
        "review",
        "---\nname: review\ndescription: Review a diff\n---\n\nSteps...",
    );
    write_skill(
        &dir,
        "deploy",
        "---\nname: deploy\ndescription: Deploy the app\n---\n",
    );

    let prompt = prompt_for(&dir);

    let skills = dir.path().join(".gamma/skills");
    assert!(prompt.contains("# Skills"), "{prompt}");
    assert!(
        prompt.contains(&format!(
            "- review: Review a diff (file: {})",
            skills.join("review/SKILL.md").display()
        )),
        "{prompt}"
    );
    assert!(
        prompt.contains(&format!(
            "- deploy: Deploy the app (file: {})",
            skills.join("deploy/SKILL.md").display()
        )),
        "{prompt}"
    );
    assert!(!prompt.contains("Steps..."), "{prompt}");
}

#[test]
fn skill_without_front_matter_is_skipped() {
    let dir = TempDir::new("prompt-bad-skill");
    write_skill(&dir, "broken", "no front matter here");
    fs::create_dir_all(dir.path().join(".gamma/skills/empty")).unwrap();

    let prompt = prompt_for(&dir);

    assert!(!prompt.contains("# Skills"), "{prompt}");
}

#[test]
fn instructions_and_skills_are_combined() {
    let dir = TempDir::new("prompt-both");
    fs::write(dir.path().join("AGENTS.md"), "Use tabs.").unwrap();
    write_skill(
        &dir,
        "review",
        "---\nname: review\ndescription: Review\n---\n",
    );

    let prompt = prompt_for(&dir);

    let instructions = prompt.find("Use tabs.").unwrap();
    let skills = prompt.find("# Skills").unwrap();
    assert!(instructions < skills, "{prompt}");
}
