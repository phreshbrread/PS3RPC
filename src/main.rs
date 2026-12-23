use activity::StatusDisplayType;
use clap::Parser;
use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity};
use ps3rpc::{connection::*, error::*, *};
use std::{error::Error, fs, net::Ipv4Addr, str::FromStr, thread, time::Duration};
use toolbox::*;

/* TODO:
 * - Offload main() logic into separate functions
 * - Prevent infinite loop on corrupt config
 * - Allow changing IP without restarting
 * - PS3 auto-discovery
 * - Apply --new-ip value on startup, writing to config */

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    // Get config file path
    let Some(config_file_path) = get_config_path() else {
        die("ERROR: Failed to get config file path");
    };

    // Delete config file if requested
    if args.delete_config {
        if let Err(err) = fs::remove_file(&config_file_path) {
            match err.kind() {
                std::io::ErrorKind::NotFound => (),
                _ => die("ERROR: Failed to delete config: {err}"),
            }
        }
    }

    // Convert file path to string slice for future usage
    let path_str: &str = config_file_path
        .to_str()
        .unwrap_or_else(|| die("Failed to convert file path to string"));

    println!("INFO: Config path: {}", path_str);

    /* Try to read from config file to a string.
     * A loop is needed so we can try load again right after we create the new config file */
    let user_config: UserConfig;
    loop {
        match load_user_config(&config_file_path) {
            Ok(cfg) => {
                user_config = cfg;
                break;
            }
            Err(err) => {
                /* --- If config doesn't exist --- */
                println!("WARNING: A valid config file could not be loaded");

                match err {
                    // Print serde's TOML deserialize error
                    ConfigError::Deserialize(err) => println!("{err}"),

                    // Ignore as other fatal errors will be handled later
                    _ => (),
                }
                println!("INFO: Creating a new config at {path_str}");

                // Create new folder & file
                if let Err(err) = create_empty_config(&config_file_path) {
                    die(format!("ERROR: Failed to create new config file: {err}"));
                }

                // Get PS3 IP from user
                let ip: Ipv4Addr;
                match args.new_ip {
                    Some(new_ip) => {
                        ip = new_ip;
                    }
                    None => loop {
                        flushed_print("Please enter PS3 IP: ");
                        match Ipv4Addr::from_str(read_line_as_string()?.trim()) {
                            Ok(new_ip) => {
                                ip = new_ip;
                                break;
                            }
                            Err(err) => {
                                println!("Invalid IP: {err}")
                            }
                        };
                    },
                }

                // Create new settings struct with user-specified IP
                let user_config =
                    UserConfig::new(ip, Duration::from_secs(5), Duration::from_secs(10));

                // Write config to file, dying if it fails
                if let Err(err) = save_user_config(&user_config, &config_file_path) {
                    die(format!("ERROR: Failed to write config file: {err}"));
                }
            }
        }
    }

    // Create Discord IPC Client
    // TODO: Handle broken pipe
    // TODO: Discord error resilience
    let mut client = DiscordIpcClient::new(DISCORD_CLIENT_ID);
    client.connect().unwrap_or_else(|err| {
        die(format!(
            "ERROR: Failed to connect to Discord IPC: {err}\n\
             INFO: Please make sure Discord and/or ARRPC is running."
        ))
    });
    let mut discord_status_state: StatusState = StatusState::Clear;

    let mut console = Console::new(&user_config.ps3_ip);

    loop {
        // TODO: Consolidate connection attempts
        // Send connection message to PS3 if we haven't already
        if !console.is_connected() {
            println!("Attempting to connect to PS3 ({})", console.ip);

            match console.connect() {
                Ok(()) => {
                    println!("Connected to PS3 ({})", console.ip);
                }
                Err(err) => {
                    println!(
                        "WARNING: Failed to connect to PS3 ({}): {}",
                        console.ip, err
                    );

                    // Wait for a while and then end the main loop early to try again
                    thread::sleep(user_config.reconnect_delay);
                    continue;
                }
            }
        }

        match console.query_game() {
            // Update the status regardless of change
            Ok(Some(current_game)) => {
                set_discord_status(&mut client, &current_game, &mut discord_status_state)
            }
            // Clear status if we haven't already
            Ok(None) if matches!(discord_status_state, StatusState::Ingame) => {
                println!("Current game: None");
                client.clear_activity().unwrap_or_else(|err| {
                    die(format!("ERROR: Failed to update Discord status: {err}"))
                });
                discord_status_state = StatusState::Clear;
            }
            // Do nothing if status is already clear
            Ok(None) => {}
            Err(err) => {
                // Create error message before passing to die()
                // TODO: Try to handle errors gracefully
                let msg = match err {
                    QueryError::Capture => {
                        String::from("ERROR: Failed to capture game ID or name with regex")
                    }
                    QueryError::Regex(err) => err.to_string(),
                    QueryError::Ureq(err) => err.to_string(),
                };

                die(format!("ERROR: {msg}"));
            }
        }

        // Delay before restarting
        thread::sleep(user_config.sleep_duration);
    }
}
