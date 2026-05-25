mod cli;
mod config;
mod init;
mod state;
mod verify;
mod watch; // Add this

use anyhow::Result;
use clap::Parser;
use cli::{Args, Subcommands};

fn main() -> Result<()> {
    let args = Args::parse();

    match args.command {
        Subcommands::Init { url, path } => {
            init::run(url, path)?;
        }
        Subcommands::Watch => {
            watch::run()?;
        }
        Subcommands::Verify { exercise } => {
            verify::run(exercise)?;
        }
        Subcommands::List => {
            verify::list()?;
        }
        Subcommands::Hint { name } => {
            verify::hint(name)?;
        }
        Subcommands::Reset => {
            match std::fs::remove_file(".rusters_state.toml") {
                Ok(_) => println!("Progress reset."),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    println!("No progress file found; nothing to reset.");
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    Ok(())
}
