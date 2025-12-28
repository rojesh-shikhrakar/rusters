use anyhow::Result;
use std::process::Command;
use console::style;

pub fn run(url: String, path: String) -> Result<()> {
    println!("{} Cloning {} into {}...", style("[Init]").bold().green(), url, path);
    
    // Check if git is installed
    let version = Command::new("git").arg("--version").output();
    if version.is_err() {
        anyhow::bail!("Git is not installed or not in PATH");
    }

    let status = Command::new("git")
        .arg("clone")
        .arg(&url)
        .arg(&path)
        .status()?;

    if !status.success() {
        anyhow::bail!("Failed to clone repository");
    }

    println!("{} Repository cloned successfully!", style("✓").bold().green());
    println!("You can now run `rusters list` to see available exercises.");

    Ok(())
}
