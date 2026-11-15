use std::path::{Path, PathBuf};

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

fn load_skill(file: PathBuf) -> anyhow::Result<Option<SkillSpec>> {
    let content = std::fs::read_to_string(&file)?;

    let Some((header, _body)) = content
        .strip_prefix("---")
        .and_then(|rest| rest.split_once("\n---"))
    else {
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
