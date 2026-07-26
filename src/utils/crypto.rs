use anyhow::Result;
use ring::rand::SystemRandom;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use once_cell::sync::Lazy;

static RNG: Lazy<Mutex<SystemRandom>> = Lazy::new(|| Mutex::new(SystemRandom::new()));

pub fn orvion_data_dir() -> PathBuf {
    let base = dirs_or_default();
    base.join("orvion")
}

fn dirs_or_default() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".orvion"))
}

pub fn ensure_directories() -> Result<()> {
    let base = orvion_data_dir();
    fs::create_dir_all(base.join("ca"))?;
    fs::create_dir_all(base.join("ca/certs"))?;
    fs::create_dir_all(base.join("projects"))?;
    fs::create_dir_all(base.join("plugins"))?;
    fs::create_dir_all(base.join("logs"))?;
    Ok(())
}

pub fn random_bytes(len: usize) -> Vec<u8> {
    let rng = RNG.lock().unwrap();
    let mut buf = vec![0u8; len];
    use ring::rand::SecureRandom;
    rng.fill(&mut buf).ok();
    buf
}
