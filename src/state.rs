use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    pub completed_exercises: HashSet<String>,
}

impl State {
    pub fn load() -> Result<Self> {
        let path = PathBuf::from(".rusters_state.toml");
        if path.exists() {
            let content = std::fs::read_to_string(path)?;
            let state: State = toml::from_str(&content)?;
            Ok(state)
        } else {
            Ok(State::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let content = toml::to_string_pretty(self)?;
        std::fs::write(".rusters_state.toml", content)?;
        Ok(())
    }

    pub fn mark_completed(&mut self, name: &str) -> Result<()> {
        self.completed_exercises.insert(name.to_string());
        self.save()
    }

    pub fn is_completed(&self, name: &str) -> bool {
        self.completed_exercises.contains(name)
    }
}
