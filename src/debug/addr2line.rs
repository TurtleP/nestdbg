use aho_corasick::AhoCorasick;
use anyhow::{Result, bail};
use serde::Deserialize;

use crate::debug::Addr2lineCommand;

use std::{
    fs::File,
    io::{BufReader, Write, stdout},
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Deserialize, Clone)]
struct Candidate {
    binary: String,
    magic: String,
    #[serde(default)]
    args: Vec<String>,
    search_path: String,
    device: String,
    runtime_base: u32,
    elf_text_base: u32,
}

const CANDIDATE_DATA: &str = include_str!("candidates.toml");

impl Candidate {
    fn offset_address(&self, address: &str) -> Result<String> {
        let value = u32::from_str_radix(address.trim_start_matches("0x"), 16)?;
        let Some(checked_sub) = value.checked_sub(self.runtime_base) else {
            bail!("Address {address} is below the platform runtime base");
        };
        let Some(checked_add) = checked_sub.checked_add(self.elf_text_base) else {
            bail!("Address {address} overflowed while rebasing");
        };
        Ok(format!("0x{:08X}", checked_add))
    }

    fn command(&self, filepath: &Path, addresses: &[String]) -> Result<()> {
        if !filepath.is_file() {
            bail!("File not found: {}", filepath.display());
        }

        if addresses.is_empty() {
            bail!("No addresses provided");
        }

        let binary_path = match std::env::var("DEVKITPRO") {
            Ok(devkitpro) => PathBuf::from(devkitpro)
                .join(&self.search_path)
                .join(&self.binary),
            Err(_) => PathBuf::from(&self.binary),
        };

        let Ok(addr2line_path) = which::which(&binary_path) else {
            bail!("{} not found", self.binary);
        };

        println!("[{}: {}]", self.device, self.binary);

        let mut command = Command::new(&addr2line_path);
        command
            .arg("-aipfCe")
            .args(&self.args)
            .arg("-e")
            .arg(filepath);

        for address in addresses {
            command.arg(self.offset_address(address)?);
        }

        let Ok(output) = command.output() else {
            bail!("Failed to execute addr2line: {:?}", addr2line_path);
        };

        stdout().write_all(&output.stdout)?;
        Ok(())
    }
}

fn find_candidate(filepath: &Path) -> Result<Option<Candidate>> {
    let reader = File::open(filepath).map(BufReader::new)?;
    let candidates: Vec<Candidate> = toml::from_str(CANDIDATE_DATA)?;

    let patterns = candidates.iter().map(|c| c.magic.as_bytes());
    let aho_corasick = AhoCorasick::new(patterns)?;

    if let Some(matched) = aho_corasick.stream_find_iter(reader).flatten().next() {
        let index = matched.pattern().as_usize();
        return Ok(Some(candidates[index].clone()));
    }
    Ok(None)
}

pub fn run(command: Addr2lineCommand) -> Result<()> {
    let filepath = std::path::absolute(command.filepath)?;
    let candidate = find_candidate(&filepath)?;

    match candidate {
        Some(candidate) => candidate.command(&filepath, &command.addresses)?,
        None => bail!("Unsupported binary or platform not detected"),
    }
    Ok(())
}
