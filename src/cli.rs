use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rusters")]
#[command(about = "A Rustlings-like CLI to manage and verify Rust exercises from a git repo", long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Subcommands,
}

#[derive(Subcommand)]
pub enum Subcommands {
    /// Initialize a new set of exercises from a git repository
    Init {
        /// The URL of the git repository to clone
        #[arg(default_value = "https://github.com/rust-lang/rustlings")]
        url: String,

        /// The path to clone into
        #[arg(long, default_value = "exercises")]
        path: String,
    },
    /// Watch for changes and automatically run verification
    Watch,
    /// Verify all exercises or a specific one
    Verify {
        /// The name of the exercise to verify (verifies all if omitted)
        #[arg(value_name = "EXERCISE")]
        exercise: Option<String>,
    },
    /// List all available exercises
    List,
    /// Show a hint for an exercise
    Hint {
        /// The name of the exercise to show a hint for
        name: String,
    },
    /// Reset all exercise progress
    Reset,
}
