use anyhow::{bail, Context, Result};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use crate::config::Config;

use std::process::Command;

fn validate_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("Profile name cannot be empty.");
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        bail!("Profile name '{}' is invalid. Only alphanumeric characters, hyphens, and underscores are allowed.", name);
    }
    Ok(())
}

pub fn add(config: &Config, name: &str) -> Result<()> {
    validate_name(name)?;

    fs::create_dir_all(&config.profiles_dir)
        .with_context(|| format!("Failed to create profiles directory: {:?}", config.profiles_dir))?;

    let profile_path = config.profile_path(name);

    if profile_path.exists() {
        bail!("Profile '{}' already exists at {:?}", name, profile_path);
    }


    if !config.target_credentials_path.exists() {
        println!(
            "No active Claude credentials found at {:?}.",
            config.target_credentials_path
        );
        println!("Creating an empty profile and prompting you to login...");

        // Create an empty file for the profile
        fs::write(&profile_path, "{}")
            .with_context(|| format!("Failed to create empty profile at {:?}", profile_path))?;

        // Switch to the newly created empty profile so that `claude login` saves to it
        switch_to_profile(config, name)?;

        // Run `claude login` interactively
        let status = Command::new("claude")
            .arg("login")
            .status()
            .context("Failed to execute `claude login`. Is Claude Code installed and in your PATH?")?;

        if status.success() {
            println!("Successfully logged in and saved to profile '{}'", name);
        } else {
            bail!("`claude login` failed or was cancelled.");
        }
    } else {
        // Copy the current credentials to the new profile
        fs::copy(&config.target_credentials_path, &profile_path).with_context(|| {
            format!(
                "Failed to copy {:?} to {:?}",
                config.target_credentials_path, profile_path
            )
        })?;

        // Now that it's copied, let's automatically switch to using it via symlink
        // so future token refreshes save to this profile.
        switch_to_profile(config, name)?;

        println!("Successfully added and switched to profile '{}'", name);
    }

    Ok(())
}

pub fn r#use(config: &Config, name: &str) -> Result<()> {
    validate_name(name)?;
    switch_to_profile(config, name)?;
    println!("Successfully switched to profile '{}'", name);
    Ok(())
}

pub fn list(config: &Config) -> Result<()> {
    if !config.profiles_dir.exists() {
        println!("No profiles found. (Directory {:?} does not exist)", config.profiles_dir);
        return Ok(());
    }

    let active_profile = get_current_profile(config);

    let mut profiles = Vec::new();
    for entry in fs::read_dir(&config.profiles_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("json") {
            if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                profiles.push(name.to_string());
            }
        }
    }

    if profiles.is_empty() {
        println!("No profiles found.");
        return Ok(());
    }

    profiles.sort();

    for profile in profiles {
        if let Some(ref active) = active_profile {
            if active == &profile {
                println!("* {} (active)", profile);
                continue;
            }
        }
        println!("  {}", profile);
    }

    Ok(())
}

pub fn current(config: &Config) -> Result<()> {
    match get_current_profile(config) {
        Some(name) => {
            println!("{}", name);
            Ok(())
        }
        None => {
            println!("No active profile (or not managed by claudeenv)");
            Ok(())
        }
    }
}

pub fn remove(config: &Config, name: &str) -> Result<()> {
    validate_name(name)?;
    let profile_path = config.profile_path(name);

    if !profile_path.exists() {
        bail!("Profile '{}' does not exist.", name);
    }

    if let Some(active) = get_current_profile(config) {
        if active == name {
            bail!("Cannot remove active profile '{}'. Switch to another profile first.", name);
        }
    }

    fs::remove_file(&profile_path)
        .with_context(|| format!("Failed to remove profile at {:?}", profile_path))?;

    println!("Successfully removed profile '{}'", name);
    Ok(())
}

// --- Helper Functions ---

fn switch_to_profile(config: &Config, name: &str) -> Result<()> {
    let profile_path = config.profile_path(name);

    if !profile_path.exists() {
        bail!("Profile '{}' not found at {:?}", name, profile_path);
    }

    let target = &config.target_credentials_path;

    // Handle existing credentials file
    if target.exists() || target.is_symlink() {
        if target.is_symlink() {
            // It's already a symlink, safe to remove
            fs::remove_file(target).context("Failed to remove existing credentials symlink")?;
        } else {
            // It's a real file, we should back it up before we destroy it
            let backup_path = target.with_extension("json.bak");
            println!(
                "Existing credentials file found. Backing up to {:?}",
                backup_path
            );
            fs::rename(target, &backup_path).context("Failed to backup existing credentials file")?;
        }
    }

    // Ensure the parent directory holding the target credentials exists
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory {:?}", parent))?;
    }

    // Create a new symlink pointing to the profile
    symlink(&profile_path, target).with_context(|| {
        format!(
            "Failed to create symlink from {:?} to {:?}",
            target, profile_path
        )
    })?;

    Ok(())
}

fn get_current_profile(config: &Config) -> Option<String> {
    let target = &config.target_credentials_path;

    if !target.is_symlink() {
        return None;
    }

    if let Ok(target_path) = fs::read_link(target) {
        // Ensure the symlink points somewhere inside our profiles directory
        if target_path.starts_with(&config.profiles_dir) {
            if let Some(name) = target_path.file_stem().and_then(|s| s.to_str()) {
                return Some(name.to_string());
            }
        }
    }

    None
}
