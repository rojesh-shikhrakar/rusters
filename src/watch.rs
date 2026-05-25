use crate::{config, verify};
use anyhow::{Context, Result};
use console::Term;
use notify::{RecursiveMode, Watcher};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

const DEBOUNCE_MS: u64 = 500;

pub fn run() -> Result<()> {
    let (config_path, _course) = config::find_config()?;
    let exercise_dir = config_path
        .parent()
        .context("config path has no parent directory")?;

    println!("Watching {} for changes...", exercise_dir.display());

    if verify::run(None).is_err() {
        println!("Fix the errors to proceed!");
    }

    let (tx, rx) = channel();
    let mut watcher = notify::recommended_watcher(tx)?;
    watcher.watch(exercise_dir, RecursiveMode::Recursive)?;

    let term = Term::stdout();
    let mut last_run = Instant::now() - Duration::from_millis(DEBOUNCE_MS + 1);

    for res in rx {
        match res {
            Ok(event) => {
                if let notify::EventKind::Modify(_) = event.kind
                    && last_run.elapsed() >= Duration::from_millis(DEBOUNCE_MS)
                {
                    last_run = Instant::now();
                    let _ = term.clear_screen();
                    if verify::run(None).is_err() {
                        println!("Fix the errors to proceed!");
                    }
                }
            }
            Err(e) => println!("watch error: {}", e),
        }
    }

    Ok(())
}
