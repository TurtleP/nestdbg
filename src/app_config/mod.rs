use anyhow::Result;
use serde::{Deserialize, Serialize};

use std::{collections::BTreeMap, net::Ipv4Addr};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocketConfig {
    pub timeout: usize,
    pub port: u16,
}

impl Default for SocketConfig {
    fn default() -> Self {
        Self {
            timeout: 3,
            port: 8000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub socket: SocketConfig,
    pub connections: BTreeMap<String, Ipv4Addr>,
}

const CONFIG_FILE_NAME: &str = "config";

impl AppConfig {
    pub fn load() -> Result<Self> {
        Ok(confy::load("nestcli", CONFIG_FILE_NAME)?)
    }

    pub fn add_connection(&mut self, name: String, ip: Ipv4Addr) -> bool {
        self.connections.insert(name, ip).is_some()
    }

    pub fn remove_connection(&mut self, name: &str) -> bool {
        self.connections.remove(name).is_some()
    }

    pub fn get_connection(&self, name: &str) -> Option<Ipv4Addr> {
        self.connections.get(name).copied()
    }

    pub fn save(&self) -> Result<()> {
        confy::store("nestcli", CONFIG_FILE_NAME, self)?;
        Ok(())
    }
}
