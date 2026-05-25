use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
pub struct Course {
    pub title: Option<String>,
    #[serde(rename = "exercises")]
    pub exercises: Vec<Exercise>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Exercise {
    pub name: String,
    pub path: PathBuf,
    pub mode: String,
    pub hint: Option<String>,
}

pub fn load_config(path: &Path) -> anyhow::Result<Course> {
    let content = std::fs::read_to_string(path)?;
    let course: Course = toml::from_str(&content)?;
    Ok(course)
}

pub fn find_config() -> anyhow::Result<(PathBuf, Course)> {
    let candidates = [
        PathBuf::from("info.toml"),
        PathBuf::from("exercises/info.toml"),
    ];
    for path in &candidates {
        if path.exists() {
            let course = load_config(path)?;
            return Ok((path.clone(), course));
        }
    }
    anyhow::bail!("Could not find info.toml. Are you in the exercises directory?");
}
