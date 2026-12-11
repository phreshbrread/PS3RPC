use activity::StatusDisplayType;
use clap::Parser;
use discord_rich_presence::{DiscordIpc, DiscordIpcClient, activity};
use ps3rpc::{connection::*, error::*, *};
use std::{error::Error, fs, net::Ipv4Addr, str::FromStr, thread, time::Duration};

// TODO: Allow changing IP without restarting
// TODO: PS3 auto-discovery
// TODO: Apply --new-ip value on startup, writing to config
fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    // Get config file path
    let Some(config_file_path) = get_config_path() else {
        die("ERROR: Failed to get config file path");
    };

    // Delete config file if requested
    if args.delete_config {
        let _ = fs::remove_file(&config_file_path);
    }

    // Convert file path to string slice for future usage
    let path_str: &str = config_file_path
        .to_str()
        .expect("Failed to convert file path to string");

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
                    ConfigReadError::TomlDeError(err) => println!("{err}"),

                    // Ignore as a fatal IO error will be handled later
                    ConfigReadError::IoError(_) => (),
                }
                println!("INFO: Creating a new config at {path_str}");

                // Create new folder & file
                if let Err(err) = create_empty_config(&config_file_path) {
                    die(format!("ERROR: Failed to create new config file: {err}").as_str());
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
                                dbg!(&ip);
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
                    UserConfig::new(ip, Duration::from_secs(10), Duration::from_secs(20));

                // Write config to file
                if let Err(err) = save_user_config(&user_config, &config_file_path) {
                    die(format!("ERROR: Failed to write config file: {err}").as_str());
                }
            }
        }
    }

    // Create Discord IPC Client
    let mut client = DiscordIpcClient::new("1535304909019418705");
    if let Err(err) = client.connect() {
        die(format!(
            "ERROR: Failed to connect to Discord IPC: {err}\n\
             INFO: Please make sure Discord and/or ARRPC is running."
        )
        .as_str());
    }

    loop {
        let conn: Option<Connection> = match Connection::new(&user_config.ps3_ip) {
            Ok(new_conn) => {
                println!("Connected to PS3 @ {}", new_conn.ip);
                Some(new_conn)
            }
            Err(err) => {
                println!("Failed to connect to PS3 @ {}: {}", user_config.ps3_ip, err);

                None
            }
        };

        if let Some(conn) = conn {
            // Unwrap the Result<> from query_game() into an Option<CurrentGame>
            let current_game = match conn.query_game() {
                Ok(game) => game,
                Err(err) => {
                    todo!("Handle error: {:#?}", err);
                }
            };
            // The following only runs if current_game is Some()
            if let Some(current_game) = current_game {
                // Output to terminal
                println!(
                    "Current Game: {} [{}]",
                    &current_game.name, &current_game.id
                );

                // Pull image based on game ID
                // TODO: Fallback to generic image if needed
                let dynamic_image_url = format!(
                    "https://raw.githubusercontent.com/aldostools/Resources/main/COV/{}.JPG",
                    current_game.id
                );

                // Create image asset for status
                let assets = activity::Assets::new().large_image(dynamic_image_url);

                // Update Discord status
                let new_status = activity::Activity::new()
                    .status_display_type(StatusDisplayType::Details)
                    .state(&current_game.id)
                    .details(&current_game.name)
                    .assets(assets);

                client.set_activity(new_status)?;
            } else {
                println!("Current game: None");
                client.clear_activity()?;
            }

            // Delay before restarting
            thread::sleep(user_config.sleep_duration);
        } else {
            // Wait for a while and then end the main loop early to try again
            thread::sleep(user_config.reconnect_delay);
        }
    }

    //let mut connected_to_ps3 = false;
    //loop {
    //    // TODO: Consolidate connection attempts
    //    // Send connection message to PS3 if we haven't already
    //    if !connected_to_ps3 {
    //        match establish_connection(&user_config.ps3_ip) {
    //            Ok(_) => {
    //                println!("Connected to PS3 ({})", user_config.ps3_ip);
    //                connected_to_ps3 = true;
    //            }
    //            Err(err) => {
    //                println!(
    //                    "Failed to connect to PS3 ({}): {}",
    //                    user_config.ps3_ip,
    //                    err.into_io()
    //                );

    //                // Wait for a while and then end the main loop early to try again
    //                thread::sleep(user_config.reconnect_delay);
    //                continue;
    //            }
    //        }
    //    }

    //}
}
