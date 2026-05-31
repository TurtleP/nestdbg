use anyhow::{Result, bail};

use crate::app_config::AppConfig;
use crate::cli::TargetCommand;
use crate::ui::table;

pub fn handle(command: TargetCommand, config: &mut AppConfig) -> Result<()> {
    match command {
        TargetCommand::Add { name, address } => {
            if name.trim().is_empty() {
                bail!("Target name cannot be empty");
            }
            let existed = config.add_connection(name.clone(), address);
            config.save()?;
            if existed {
                println!("Target '{name}' updated.");
            } else {
                println!("Target '{name}' added.");
            }
            Ok(())
        }
        TargetCommand::Remove { name } => {
            if name.trim().is_empty() {
                bail!("Target name cannot be empty");
            }
            let removed = config.remove_connection(&name);
            config.save()?;
            if removed {
                println!("Target '{name}' removed.");
            } else {
                println!("Target '{name}' not found.");
            }
            Ok(())
        }
        TargetCommand::List => {
            if config.connections.is_empty() {
                println!("No targets found.");
                return Ok(());
            }
            table::print_targets(&config.connections);
            Ok(())
        }
    }
}
