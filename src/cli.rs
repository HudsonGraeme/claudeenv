use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "claudeenv",
    version,
    about = "Manage multiple Claude Code accounts and configurations",
    long_about = "A tool like nvm or nvm for Claude Code to seamlessly switch between multiple credentials/accounts."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Copies the currently active Claude credentials to a new named profile
    Add {
        /// The name of the profile to create
        name: String,
    },
    /// Switches the active Claude credentials to the specified profile via a symlink
    Use {
        /// The name of the profile to use
        name: String,
    },
    /// Lists all available profiles
    List,
    /// Shows the name of the currently active profile
    Current,
    /// Removes a specified profile
    Remove {
        /// The name of the profile to delete
        name: String,
    },
}
