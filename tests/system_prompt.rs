use std::fs;

use gamma::build_system_prompt;

mod common;
use common::TempDir;

const BASE: &str = "You are a developer";

#[test]
fn without_instructions_the_prompt_is_base_and_environment() {
    let dir = TempDir::new("prompt-empty");

    let prompt = build_system_prompt(BASE, dir.path());

    assert!(prompt.starts_with(BASE), "{prompt}");
    assert!(
        prompt.contains(&format!("- Working directory: {}", dir.path().display())),
        "{prompt}"
    );
    assert!(!prompt.contains("# Project instructions"), "{prompt}");
}

#[test]
fn agents_md_is_appended_to_the_base() {
    let dir = TempDir::new("prompt-agents");
    fs::write(dir.path().join("AGENTS.md"), "Use tabs.").unwrap();

    let prompt = build_system_prompt(BASE, dir.path());

    assert!(prompt.starts_with(BASE), "{prompt}");
    assert!(
        prompt.contains("# Project instructions (AGENTS.md)\n\nUse tabs."),
        "{prompt}"
    );
}
