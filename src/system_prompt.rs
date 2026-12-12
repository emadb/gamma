use std::path::Path;

const INSTRUCTION_FILE: &str = "AGENTS.md";

pub fn build_system_prompt(system_prompt: &str, root: &Path) -> String {
    let env = environment(root);

    // TODO LATER
    // let skills = load_skills(&root.join(".gamma/skills"));

    let mut prompt = format!("{system_prompt}\n\n{env}");
    if let Ok(instructions) = std::fs::read_to_string(root.join(INSTRUCTION_FILE)) {
        prompt.push_str(&format!(
            "\n\n# Project instructions ({INSTRUCTION_FILE})\n\n{instructions}\n\n"
        ));
    }

    // TODO LATER
    // if let Some(skills) = build_skills_prompt(&skills) {
    //     prompt.push_str("\n\n");
    //     prompt.push_str(&skills);
    // }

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
