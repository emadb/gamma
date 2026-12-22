use std::fs;

use gamma::{SKILLS_DIR, load_skills, parse_skill_command, skill_prompt};

mod common;
use common::TempDir;

#[test]
fn skill_command_splits_name_and_prompt() {
    assert_eq!(
        parse_skill_command("/skill review check main.rs"),
        Some(("review", "check main.rs"))
    );
    assert_eq!(
        parse_skill_command("/skill review\nline one\nline two"),
        Some(("review", "line one\nline two"))
    );
}

#[test]
fn skill_command_without_prompt_has_empty_prompt() {
    assert_eq!(parse_skill_command("/skill review"), Some(("review", "")));
}

#[test]
fn skill_command_without_name_has_empty_name() {
    assert_eq!(parse_skill_command("/skill"), Some(("", "")));
}

#[test]
fn other_lines_are_not_skill_commands() {
    assert_eq!(parse_skill_command("/skills"), None);
    assert_eq!(parse_skill_command("use the /skill review"), None);
    assert_eq!(parse_skill_command("hello"), None);
}

#[test]
fn skill_prompt_contains_body_and_request() {
    let dir = TempDir::new("skill-prompt");
    let skill_dir = dir.path().join(SKILLS_DIR).join("review");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: review\ndescription: Review a diff\n---\n\nRead checklist.md, then review.\n",
    )
    .unwrap();
    let skills = load_skills(&dir.path().join(SKILLS_DIR));

    let prompt = skill_prompt(&skills[0], "check main.rs");

    assert!(
        prompt.expect("{prompt}").contains("<skill name=\"review\">\nRead checklist.md, then review.\n</skill>"),
    );
    let prompt = skill_prompt(&skills[0], "check main.rs");
    assert!(!prompt.expect("{prompt}").contains("description: Review a diff"));
    let prompt = skill_prompt(&skills[0], "check main.rs");
    assert!(prompt.expect("{prompt}").ends_with("check main.rs"));
}

#[test]
fn skill_prompt_without_request_ends_with_the_skill() {
    let dir = TempDir::new("skill-prompt-empty");
    let skill_dir = dir.path().join(SKILLS_DIR).join("deploy");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: deploy\ndescription: Deploy\n---\nRun the deploy.",
    )
    .unwrap();
    let skills = load_skills(&dir.path().join(SKILLS_DIR));

    let prompt = skill_prompt(&skills[0], "");

    assert!(prompt.expect("{prompt}").trim_end().ends_with("</skill>"));
}
