use std::path::{Path, PathBuf};

pub const SKILLS_DIR: &str = ".gamma/skills";
const SKILL_COMMAND: &str = "/skill";

#[derive(Debug)]
pub struct SkillSpec {
    pub name: String,
    pub description: String,
    pub path: PathBuf,
}

pub fn load_skills(skills_directory: &Path) -> Vec<SkillSpec> {
    let Ok(files) = std::fs::read_dir(skills_directory) else {
        return Vec::new();
    };

    let skills: Vec<SkillSpec> = files
        .filter_map(Result::ok)
        .filter_map(|s| load_skill(s.path().join("SKILL.md")).ok().flatten())
        .collect();

    skills
}

pub fn parse_skill_command(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix(SKILL_COMMAND)?;
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }

    let rest = rest.trim();
    Some(match rest.split_once(char::is_whitespace) {
        Some((name, prompt)) => (name, prompt.trim()),
        None => (rest, ""),
    })
}

pub fn skill_prompt(skill: &SkillSpec, prompt: &str) -> anyhow::Result<String> {
    let content = std::fs::read_to_string(&skill.path)?;
    let body = split_front_matter(&content).map_or(content.as_str(), |(_, body)| body);

    Ok(format!(
        "Run the skill `{}` and follow its instructions. \n\n\
         <skill name=\"{}\">\n{}\n</skill>\n\n\
         {prompt}",
        skill.name,
        skill.name,
        body.trim(),
    ))
}

fn split_front_matter(content: &str) -> Option<(&str, &str)> {
    content
        .strip_prefix("---")
        .and_then(|rest| rest.split_once("\n---"))
}

fn load_skill(file: PathBuf) -> anyhow::Result<Option<SkillSpec>> {
    let content = std::fs::read_to_string(&file)?;

    let Some((header, _body)) = split_front_matter(&content) else {
        return Ok(None);
    };

    let mut name = "";
    let mut description = "";

    for line in header.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };

        match key.trim() {
            "name" => name = value.trim(),
            "description" => description = value.trim(),
            _ => {}
        }
    }

    Ok(Some(SkillSpec {
        name: name.to_string(),
        description: description.to_string(),
        path: file,
    }))
}

pub async fn get_skill(skills: &[SkillSpec], name: &str, args: &str) -> Option<String> {
    let skill = skills.iter().find(|s| s.name == name)?;
    skill_prompt(skill, args).ok()
}
