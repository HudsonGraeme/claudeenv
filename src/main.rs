mod cli;
mod commands;
mod config;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use config::Config;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::new()?;

    match &cli.command {
        Commands::Add { name } => commands::add(&config, name),
        Commands::Use { name } => commands::r#use(&config, name),
        Commands::List => commands::list(&config),
        Commands::Current => commands::current(&config),
        Commands::Remove { name } => commands::remove(&config, name),
    }
}
