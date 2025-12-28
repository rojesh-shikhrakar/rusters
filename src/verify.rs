use crate::config::{self, Course, Exercise};
use crate::state::State;
use anyhow::{Context, Result};
use console::style;
use std::path::{Path, PathBuf};

fn find_config() -> Result<(PathBuf, Course)> {
    // Try current directory then "exercises" directory
    let potential_paths = vec![
        PathBuf::from("info.toml"),
        PathBuf::from("exercises/info.toml"),
    ];

    for path in potential_paths {
        if path.exists() {
            let course = config::load_config(&path)?;
            return Ok((path, course));
        }
    }

    anyhow::bail!("Could not find info.toml. Are you in the exercises directory?");
}

fn verify_exercise(config_file_path: &Path, exercise: &Exercise) -> Result<()> {
    let exercise_path = config_file_path.parent().unwrap().join(&exercise.path);

    println!("{} {}\n", style("Verifying").bold().green(), exercise.name);

    // Create a temporary directory for output
    let temp_dir = tempfile::tempdir()?;
    let out_file = temp_dir.path().join(&exercise.name);

    let mut cmd = std::process::Command::new("rustc");
    cmd.arg(&exercise_path)
        .arg("-o")
        .arg(&out_file)
        .arg("--edition")
        .arg("2021")
        .arg("--color")
        .arg("always");

    if exercise.mode == "test" {
        cmd.arg("--test");
    }

    let output = cmd.output()?;

    if !output.status.success() {
        println!("{}", String::from_utf8_lossy(&output.stderr));
        println!(
            "{} {}\n",
            style("!").bold().red(),
            style("Compilation failed").bold().red()
        );
        if let Some(hint) = &exercise.hint {
            println!("{}", style("Hint:").bold().blue());
            println!("{}", hint);
        }
        anyhow::bail!("Compilation failed");
    }

    // If it's a test, run the executable
    if exercise.mode == "test" {
        let status = std::process::Command::new(&out_file)
            .arg("--color")
            .arg("always")
            .status()?;

        if !status.success() {
            println!(
                "{} {}\n",
                style("!").bold().red(),
                style("Tests failed").bold().red()
            );
            anyhow::bail!("Tests failed");
        }
    }

    println!(
        "{} {}\n",
        style("✓").bold().green(),
        style("Successfully verified!").bold().green()
    );

    // Update state
    if let Ok(mut state) = State::load() {
        if let Err(e) = state.mark_completed(&exercise.name) {
            println!("Failed to save state: {}", e);
        }
    }

    Ok(())
}

fn verify_all() -> Result<()> {
    let (config_path, course) = find_config()?;

    for exercise in course.exercises {
        if let Err(_) = verify_exercise(&config_path, &exercise) {
            return Ok(()); // Stop on first failure
        }
    }
    println!(
        "{} {}",
        style("ALL EXERCISES COMPLETED!").bold().green(),
        style("Great job!").bold().green()
    );
    Ok(())
}

pub fn run(exercise_name: Option<String>) -> Result<()> {
    let (config_path, course) = find_config()?;

    match exercise_name {
        Some(name) => {
            let exercise = course
                .exercises
                .iter()
                .find(|e| e.name == name)
                .context("Exercise not found")?;
            verify_exercise(&config_path, exercise)?;
        }
        None => verify_all()?,
    }
    Ok(())
}

pub fn list() -> Result<()> {
    let (_, course) = find_config()?;
    let state = State::load()?;

    println!(
        "{}",
        style(course.title.unwrap_or_else(|| "Rust Exercises".to_string()))
            .bold()
            .underlined()
    );

    for exercise in course.exercises {
        let status = if state.is_completed(&exercise.name) {
            style("✓").green().bold()
        } else {
            style(" ").dim()
        };
        println!("[{}] {}", status, exercise.name);
    }
    Ok(())
}

pub fn hint(name: String) -> Result<()> {
    let (_, course) = find_config()?;
    let exercise = course
        .exercises
        .iter()
        .find(|e| e.name == name)
        .context("Exercise not found")?;

    if let Some(hint) = &exercise.hint {
        println!("{}", style("Hint:").bold().blue());
        println!("{}", hint);
    } else {
        println!("No hint available for {}", name);
    }
    Ok(())
}
