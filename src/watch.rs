use crate::{config, verify};
use anyhow::Result;
use notify::{RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::mpsc::channel;

fn find_config() -> Result<(PathBuf, config::Course)> {
    // Similar to verify logic - logic duplication for now, could acturally export it from verify or config?
    // Let's just lookup same paths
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

pub fn run() -> Result<()> {
    let (config_path, _course) = find_config()?;
    let exercise_dir = config_path.parent().unwrap();

    println!("Watching {} for changes...", exercise_dir.display());

    // Verify all initially
    if let Err(_) = verify::run(None) {
        println!("Fix the errors to proceed!");
    }

    let (tx, rx) = channel();

    // Automatically select the best implementation for your platform.
    let mut watcher = notify::recommended_watcher(tx)?;

    // Watch the directory
    watcher.watch(exercise_dir, RecursiveMode::Recursive)?;

    // Debounce logic could be added here, but for now simple loop
    for res in rx {
        match res {
            Ok(event) => {
                match event.kind {
                    notify::EventKind::Modify(_) => {
                        // Simple debounce/filter could go here.
                        // For now, re-run verify all or try to match file to exercise.
                        // Simplest: clear screen and verify all.
                        print!("{}[2J", 27 as char);
                        if let Err(_) = verify::run(None) {
                            println!("Fix the errors to proceed!");
                        }
                    }
                    _ => {}
                }
            }
            Err(e) => println!("watch error: {:?}", e),
        }
    }

    Ok(())
}
