use ureq::http::Response;

use crate::CurrentGame;
use std::{net::Ipv4Addr, process::Command};

#[derive(Debug)]
pub struct Connection {
    pub ip: Ipv4Addr,
    pub game: Option<CurrentGame>,
    pub query_url: String,
}

//pub fn query_game_mapi(ip: &Ipv4Addr) {
//    // TODO: See if this is possible using mapi
//    // Example command on Linux:
//    // printf "PS3 GETFWVERSION\r\nDISCONNECT\r\n" | nc -w 2 192.168.20.8 7887
//    todo!();
//}

// TODO: Replace query_game() with this new version that uses cpursx.ps3
pub fn query_game_cpursx(ip: &Ipv4Addr) -> Result<String, ureq::Error> {
    let url = format!("http://{}/cpursx.ps3", ip);
    let r = ureq::get(url).call()?.into_body().read_to_string()?;
    dbg!(&r);
    todo!("Finish query_game_cpursx()");
}

impl Connection {
    pub fn new(ip: &Ipv4Addr) -> Result<Connection, ureq::Error> {
        let url = format!(
            "http://{}/notify.ps3mapi?msg=Rich+Presence+connection+established&icon=0&snd=",
            ip
        );
        //ureq::get(url).call()?;

        Ok(Connection {
            ip: ip.clone(),
            game: None,
            query_url: format!("http://{}/klic.ps3", ip),
        })
    }

    pub fn query_game(&self) -> Result<Option<CurrentGame>, ureq::Error> {
        // Get the raw klic page from the PS3
        let page: String = match ureq::get(&self.query_url).call() {
            Ok(response) => response.into_body().read_to_string()?,
            Err(err) => todo!("{err}\nHandle ureq::get(url).call() failure"),
        };

        // Parse the page, returning either Some or None
        if page.contains("KLIC: Not in-game!") {
            return Ok(None);
        } else {
            // Safe to use unwrap here because this won't run if we don't have the page
            let (mut trimmed_page, _) = page.split_once("</H2>").unwrap();
            (_, trimmed_page) = trimmed_page.split_once("<h2>").unwrap();

            if trimmed_page.len() > 1 {
                let (id, game) = trimmed_page.split_at(10);
                return Ok(Some(CurrentGame::new(id.trim_end(), game)));
            } else {
                return Ok(None);
            }
        }
    }
    pub fn set_game(&mut self) -> Result<(), ureq::Error> {
        // Get the raw klic page from the PS3
        let page: String = match ureq::get(&self.query_url).call() {
            Ok(response) => response.into_body().read_to_string()?,
            Err(err) => todo!("{err}\nHandle ureq::get(url).call() failure"),
        };

        // Parse the page, returning either Some or None
        if page.contains("KLIC: Not in-game!") {
            self.game = None;
            Ok(())
        } else {
            // Safe to use unwrap here because this won't run if we don't have the page
            let (mut trimmed_page, _) = page.split_once("</H2>").unwrap();
            (_, trimmed_page) = trimmed_page.split_once("<h2>").unwrap();

            if trimmed_page.len() > 1 {
                let (id, game) = trimmed_page.split_at(10);
                self.game = Some(CurrentGame::new(id.trim_end(), game));
                Ok(())
            } else {
                self.game = None;
                Ok(())
            }
        }
    }
}

#[derive(Debug)]
pub enum ConnectionError {
    Ureq(ureq::Error),
}
impl From<ureq::Error> for ConnectionError {
    fn from(value: ureq::Error) -> Self {
        ConnectionError::Ureq(value)
    }
}
impl std::fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConnectionError::Ureq(err) => write!(f, "{err}"),
        }
    }
}
