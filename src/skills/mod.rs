use std::path::PathBuf;

#[derive(Debug)]
pub struct SkillSpec {
    pub name: String,
    pub description: String,
    pub path: PathBuf,
}

pub fn load_skills(skills_directory: &str) -> Vec<SkillSpec> {
    let Ok(files) = std::fs::read_dir(skills_directory) else {
        return Vec::new();
    };

    let skills: Vec<SkillSpec> = files
        .filter_map(Result::ok)
        .map(|x| {
            let skill_file = x.path().join("SKILL.md");
            load_skill(skill_file)
        })
        .collect();

    skills
}

fn load_skill(file: PathBuf) -> SkillSpec {
    let content = std::fs::read_to_string(file.clone()).unwrap();

    let rest = content.strip_prefix("---").unwrap();
    let (header, _body) = rest.split_once("\n---").unwrap();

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

    SkillSpec {
        name: name.to_string(),
        description: description.to_string(),
        path: file.clone(),
    }
}
