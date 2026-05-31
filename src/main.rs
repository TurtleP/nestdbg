use anyhow::Result;
use clap::Parser;

mod app_config;
mod cli;
mod debug;
mod target;
mod ui;

use app_config::AppConfig;
use cli::Command;

fn main() -> Result<()> {
    let args = cli::Cli::parse();

    match args.command {
        Command::Target { command } => {
            let mut config = AppConfig::load()?;
            target::handle(command, &mut config)?;
        }
        Command::Debug { command } => {
            debug::handle(command)?;
        }
    }
    Ok(())
}
