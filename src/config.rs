use serde::Deserialize;
use std::path::PathBuf;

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

pub fn load_config(path: &std::path::Path) -> anyhow::Result<Course> {
    let content = std::fs::read_to_string(path)?;
    let course: Course = toml::from_str(&content)?;
    Ok(course)
}
