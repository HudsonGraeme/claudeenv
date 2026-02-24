use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::path::PathBuf;

pub struct Config {
    /// Base directory for claudeenv profiles: `~/.claudeenv/profiles/`
    pub profiles_dir: PathBuf,
    /// Path to the system's active Claude Code credentials file: `~/.claude.json`
    pub target_credentials_path: PathBuf,
}

impl Config {
    pub fn new() -> Result<Self> {
        let Some(base_dirs) = directories::BaseDirs::new() else {
            anyhow::bail!("Could not determine the home directory.");
        };

        let home_dir = base_dirs.home_dir();

        // Target path where Claude Code looks for credentials
        let target_credentials_path = home_dir.join(".claude.json");

        // Use standard project dirs or put in home directory for simplicity
        // We'll use ~/.claudeenv consistently as requested
        let claudeenv_dir = home_dir.join(".claudeenv");
        let profiles_dir = claudeenv_dir.join("profiles");

        Ok(Self {
            profiles_dir,
            target_credentials_path,
        })
    }

    pub fn profile_path(&self, name: &str) -> PathBuf {
        self.profiles_dir.join(format!("{}.json", name))
    }
}
