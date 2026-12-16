use regex::Regex;
use std::net::Ipv4Addr;

use crate::error::QueryError;

#[derive(Debug)]
pub struct CurrentGame {
    pub id: Box<str>,
    pub name: Box<str>,
}

impl CurrentGame {
    pub fn new(id: &str, name: &str) -> Self {
        CurrentGame {
            id: Box::from(id),
            name: Box::from(name),
        }
    }
}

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

impl Connection {
    pub fn new(ip: &Ipv4Addr) -> Result<Connection, ureq::Error> {
        // TODO: Only send connection message once
        /* let url = format!(
            "http://{}/notify.ps3mapi?msg=Rich+Presence+connection+established&icon=0&snd=",
            ip
        );
        ureq::get(url).call()?; */

        Ok(Connection {
            ip: ip.clone(),
            game: None,
            query_url: format!("http://{}/klic.ps3", ip),
        })
    }

    pub fn query_game_cpursx(&mut self) -> Result<(), QueryError> {
        let url = format!("http://{}/cpursx.ps3", self.ip);

        let body_string: String = ureq::get(url).call()?.into_body().read_to_string()?;

        let reg =
            Regex::new(r"<H2>\s*<a[^>]*>([A-Z]{4}\d{5})</a>\s*<a[^>]*>(.+?)(?:\s+\d+\.\d+)?</a>")?;
        let captures = reg.captures(body_string.as_str());

        match captures {
            Some(captures) => {
                self.game = Some(CurrentGame::new(
                    captures.get(1).ok_or(QueryError::Capture)?.as_str(), // ID
                    captures.get(2).ok_or(QueryError::Capture)?.as_str().trim(), // Game
                ));
                Ok(())
            }
            None => {
                self.game = None;
                Ok(())
            }
        }
    }

    /* pub fn query_game(&self) -> Result<Option<CurrentGame>, ureq::Error> {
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
    } */

    /* pub fn set_game(&mut self) -> Result<(), ureq::Error> {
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
    } */
}
