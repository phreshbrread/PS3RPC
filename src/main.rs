use clap::Parser;
use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{Activity, StatusDisplayType, Assets},
};
use ps3rpc::{connection::*, error::*, *};
use std::{error::Error, net::Ipv4Addr, str::FromStr, thread, time::Duration};

// http://<PS3 ID>/klic.ps3 is the main Webman info page we need
// TODO: Use cpursc.ps3 instead

/* TODO: Input listener thread
 * Listen for a specified key, which, when activated, will allow the user to stop connection
 * attempt and enter a new IP. */

/* TODO: Allow for changing IP without touching config file
 * Do this with a --new-ip flag or something */
fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    // Get config file path
    let Some(config_file_path) = get_config_path() else {
        die("ERROR: Failed to get config file path".into());
    };

    let path_str: &str = config_file_path.to_str().unwrap();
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

    let mut connected_to_ps3 = false;
    let webman_url = format!("http://{}/klic.ps3", user_config.ps3_ip);

    let mut current_game: Option<CurrentGame>;

    // Create Discord IPC Client
    let mut client = DiscordIpcClient::new("1535304909019418705");
    match client.connect() {
        Ok(()) => (),
        Err(err) => {
            die(format!(
                "ERROR: Failed to connect to Discord IPC: {err}\n\
                INFO: Please make sure Discord and/or ARRPC is running."
            ));
        }
    }

    loop {
        // TODO: Consolidate connection attempts
        // Send connection message to PS3 if we haven't already
        if !connected_to_ps3 {
            println!("Attempting to connect to PS3 ({})", user_config.ps3_ip);

            match establish_connection(&user_config.ps3_ip) {
                Ok(_) => {
                    println!("Connected to PS3 ({})", user_config.ps3_ip);
                    connected_to_ps3 = true;
                }
                Err(err) => {
                    println!(
                        "Failed to connect to PS3 ({}): {}",
                        user_config.ps3_ip,
                        err
                    );

                    // Wait for a while and then end the main loop early to try again
                    thread::sleep(user_config.reconnect_delay);
                    continue;
                }
            }
        }

        // Handle page manipulation in it's own scope so we can drop whatever data we don't need
        // TODO: Extract into function
        {
            let page: String = match ureq::get(webman_url.as_str()).call() {
                Ok(mut response) => response.body_mut().read_to_string()?,
                Err(err) => {
                    println!(
                        "Failed to connect to PS3 ({}): {}",
                        user_config.ps3_ip,
                        err.into_io()
                    );

                    // Reset connection status and end loop early
                    connected_to_ps3 = false;
                    thread::sleep(user_config.reconnect_delay);
                    continue;
                }
            };

            if page.contains("KLIC: Not in-game!") {
                current_game = None;
            } else {
                let (mut trimmed_page, _) = page.split_once("</H2>").unwrap();
                (_, trimmed_page) = trimmed_page.split_once("<h2>").unwrap();

                if trimmed_page.len() > 1 {
                    let (id, game) = trimmed_page.split_at(10);
                    current_game = Some(CurrentGame::new(id.trim_end(), game));
                } else {
                    current_game = None;
                }
            }
        }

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
            let assets = Assets::new().large_image(dynamic_image_url);

            // Update Discord status
            let new_status = Activity::new()
                .status_display_type(StatusDisplayType::Details)
                .state(&*current_game.id)
                .details(&*current_game.name)
                .assets(assets);

            client.set_activity(new_status)?;
        } else {
            println!("Current game: None");
            client.clear_activity()?;
        }

        // Delay before restarting
        thread::sleep(user_config.sleep_duration);
    }
}

pub fn query_game(ip: &str) {
    todo!();
}

pub enum ConnectionType {
    Establish(Box<str>, u8),
    QueryGame(Box<str>),
}
