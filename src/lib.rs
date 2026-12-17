pub mod connection;
pub mod error;
use clap::Parser;
use error::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    net::Ipv4Addr,
    path::PathBuf,
    time::Duration,
};

pub const DISCORD_CLIENT_ID: &str = "1535304909019418705";

#[derive(Parser, Debug)]
#[command(version)]
pub struct Args {
    /// Set new PS3 IP address to use
    #[arg(short, long)]
    pub new_ip: Option<Ipv4Addr>,

    /// Reset config file
    #[arg(short, long)]
    pub delete_config: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UserConfig {
    pub ps3_ip: Ipv4Addr,
    pub sleep_duration: Duration,
    pub reconnect_delay: Duration,
}

impl UserConfig {
    pub fn new(ps3_ip: Ipv4Addr, sleep_duration: Duration, reconnect_delay: Duration) -> Self {
        UserConfig {
            ps3_ip: ps3_ip,
            sleep_duration,
            reconnect_delay,
        }
    }
}

pub fn get_config_path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("ps3rpc").join("settings.toml"))
}

pub fn get_cache_path() -> Option<PathBuf> {
    Some(dirs::cache_dir()?.join("ps3rpc"))
}

pub fn create_config_dir(path: &PathBuf) -> Result<(), std::io::Error> {
    // TODO: Fall back to safe default path
    let p = path
        .parent()
        .unwrap_or_else(|| die("Failed to find path parent directories"));
    fs::create_dir_all(p)?;

    Ok(())
}

pub fn create_empty_config(path: &PathBuf) -> Result<(), io::Error> {
    // Create the path first, then create the file
    create_config_dir(&path)?;
    fs::File::create(&path)?;

    Ok(())
}

pub fn load_user_config(path: &PathBuf) -> Result<UserConfig, ConfigReadError> {
    let cfg_string: String = fs::read_to_string(&path)?;

    Ok(toml::from_str(&cfg_string)?)
}

pub fn save_user_config(cfg: &UserConfig, path: &PathBuf) -> Result<(), ConfigWriteError> {
    let toml_str = toml::to_string(&cfg)?;

    std::fs::write(&path, &toml_str)?;

    Ok(())
}

pub fn flushed_print<T>(str: T)
where
    T: Into<Box<str>>,
{
    print!("{}", str.into());
    let _ = std::io::stdout().flush();
}

pub fn read_line_as_string() -> Result<String, io::Error> {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;

    Ok(input)
}

pub fn any_key_continue() {
    flushed_print("Press enter to continue.");
    let _ = io::stdin().read_line(&mut String::new());
}

pub fn die<T>(msg: T) -> !
where
    T: Into<Box<str>>,
{
    println!("{}", msg.into());
    any_key_continue();
    std::process::exit(1);
}
