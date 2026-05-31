use anyhow::Result;
use clap::{Args, Subcommand};

use std::{convert::Infallible, net::Ipv4Addr, path::PathBuf, str::FromStr};

mod addr2line;
mod attach;
mod socket;

#[derive(Subcommand, Debug)]
pub enum DebugCommand {
    /// Attach to a remote target
    Attach(AttachCommand),
    /// Resolve instruction addresses with addr2line
    Addr2line(Addr2lineCommand),
}

#[derive(Debug, Clone)]
pub enum AttachTarget {
    Name(String),
    Address(Ipv4Addr),
}

impl FromStr for AttachTarget {
    type Err = Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if let Ok(addr) = value.parse::<Ipv4Addr>() {
            Ok(Self::Address(addr))
        } else {
            Ok(Self::Name(value.to_owned()))
        }
    }
}

#[derive(Args, Debug)]
pub struct AttachCommand {
    /// Configured target name or IPv4 address
    pub target: AttachTarget,
    /// Optional file to copy debug output into
    pub logfile: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct Addr2lineCommand {
    /// Path to the local binary or ELF file
    pub filepath: PathBuf,
    /// Addresses to resolve
    pub addresses: Vec<String>,
}

pub fn handle(command: DebugCommand) -> Result<()> {
    match command {
        DebugCommand::Attach(attach) => attach::run(attach),
        DebugCommand::Addr2line(addr2line) => addr2line::run(addr2line),
    }
}
