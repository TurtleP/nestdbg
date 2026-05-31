use std::{
    fs::File,
    io::{Write, stdout},
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};

use anyhow::{Result, anyhow};

use crate::AppConfig;
use crate::debug::socket::Socket;
use crate::debug::{AttachCommand, AttachTarget};
use crate::ui::progress;

pub fn run(command: AttachCommand) -> Result<()> {
    let config = AppConfig::load()?;
    let address = resolve_target(&command.target, &config)?;
    let socket_address = SocketAddr::from((address, config.socket.port));
    let timeout = Duration::from_secs(config.socket.timeout as u64);

    let pending = progress::connect_spinner(format!("Connecting to {socket_address}"))?;
    let mut socket = match Socket::connect(socket_address, Some(timeout)) {
        Ok(socket) => {
            pending.finish_with_message(format!("Connected to {socket_address}."));
            socket
        }
        Err(error) => {
            pending.abandon_with_message(format!("Failed to connect to {socket_address}."));
            return Err(error.into());
        }
    };

    let mut logfile = command.logfile.map(File::create).transpose()?;
    while let Some(data) = socket.read()? {
        stdout().write_all(data)?;
        if let Some(file) = logfile.as_mut() {
            file.write_all(data)?;
        }
    }

    Ok(())
}

fn resolve_target(target: &AttachTarget, config: &AppConfig) -> Result<Ipv4Addr> {
    match target {
        AttachTarget::Name(name) => config.get_connection(name),
        AttachTarget::Address(addr) => Some(*addr),
    }
    .ok_or_else(|| anyhow!("Target not found"))
}
