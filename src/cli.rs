use clap::{Parser, Subcommand};

use crate::debug::DebugCommand;

use std::net::Ipv4Addr;

#[derive(Parser, Debug)]
#[command(author = "support@lovebrew.org", version, about, long_about = None)]
#[command(name = "nestcli")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Add, remove, or list configured target devices
    #[command(alias = "c")]
    Target {
        #[command(subcommand)]
        command: TargetCommand,
    },
    /// Tools for debugging builds and resolving symbols
    #[command(alias = "dbg")]
    Debug {
        #[command(subcommand)]
        command: DebugCommand,
    },
}

#[derive(Subcommand, Debug)]
pub enum TargetCommand {
    /// Add a new connection
    Add { name: String, address: Ipv4Addr },
    /// Remove a connection
    #[command(visible_alias = "rm", aliases = ["delete", "del"])]
    Remove { name: String },
    /// List all connections
    #[command(visible_alias = "ls", aliases = ["show", "all"])]
    List,
}
