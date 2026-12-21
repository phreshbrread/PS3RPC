pub mod connection;
pub mod error;
use activity::StatusDisplayType;
use clap::Parser;
use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity};
use error::*;
use serde::{Deserialize, Serialize};
use std::{fs, io, net::Ipv4Addr, path::PathBuf, time::Duration};
use toolbox::*;

use crate::connection::CurrentGame;

pub const DISCORD_CLIENT_ID: &str = "1535304909019418705";

// TODO: Use this instead of StatusState
pub enum CurrentStatus {
    Ingame(CurrentGame),
    Clear,
}
pub fn set_discord_status_new(
    client: &mut discord_rich_presence::DiscordIpcClient,
    current_status: CurrentStatus,
) {
    // Output to terminal
    println!("Current Game: {}", &current_game);

    // Pull image based on game ID
    let dynamic_image_url = format!(
        "https://raw.githubusercontent.com/aldostools/Resources/main/COV/{}.JPG",
        current_game.id()
    );

    // Create image asset for status
    let assets = activity::Assets::new().large_image(dynamic_image_url);

    // Update Discord status
    let new_status = activity::Activity::new()
        .status_display_type(StatusDisplayType::Details)
        .state(current_game.id())
        .details(current_game.name())
        .assets(assets);

    client
        .set_activity(new_status)
        .unwrap_or_else(|err| die(format!("ERROR: Failed to update Discord status: {err}")));
    *discord_status_state = StatusState::Ingame;
}

pub enum StatusState {
    Ingame,
    Clear,
}

// TODO: Put current_game in StatusState::Ingame
pub fn set_discord_status(
    client: &mut discord_rich_presence::DiscordIpcClient,
    current_game: &CurrentGame,
    discord_status_state: &mut StatusState,
) {
    // Output to terminal
    println!("Current Game: {}", &current_game);

    // Pull image based on game ID
    let dynamic_image_url = format!(
        "https://raw.githubusercontent.com/aldostools/Resources/main/COV/{}.JPG",
        current_game.id()
    );

    // Create image asset for status
    let assets = activity::Assets::new().large_image(dynamic_image_url);

    // Update Discord status
    let new_status = activity::Activity::new()
        .status_display_type(StatusDisplayType::Details)
        .state(current_game.id())
        .details(current_game.name())
        .assets(assets);

    client
        .set_activity(new_status)
        .unwrap_or_else(|err| die(format!("ERROR: Failed to update Discord status: {err}")));
    *discord_status_state = StatusState::Ingame;
}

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

pub fn load_user_config(path: &PathBuf) -> Result<UserConfig, ConfigError> {
    let cfg_string: String = fs::read_to_string(&path)?;

    Ok(toml::from_str(&cfg_string)?)
}

pub fn save_user_config(cfg: &UserConfig, path: &PathBuf) -> Result<(), ConfigError> {
    let toml_str = toml::to_string(&cfg)?;

    std::fs::write(&path, &toml_str)?;

    Ok(())
}
