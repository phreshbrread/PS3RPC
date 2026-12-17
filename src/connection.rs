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

impl std::fmt::Display for CurrentGame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} [{}]", self.name, self.id)
    }
}

#[derive(Debug)]
pub struct Console {
    pub ip: Ipv4Addr,
    connected: bool,
}

impl Console {
    pub fn new(ip: &Ipv4Addr) -> Console {
        Console {
            ip: *ip,
            connected: false,
        }
    }

    pub fn is_connected(&self) -> bool {
        self.connected
    }

    pub fn connect(&mut self) -> Result<(), ureq::Error> {
        let url = format!(
            "http://{}/notify.ps3mapi?msg=Rich+Presence+connection+established&icon=0&snd=",
            self.ip
        );

        //let response = ureq::get(url).call()?;
        let _ = ureq::get(url).call()?;

        self.connected = true;

        return Ok(());
    }

    pub fn query_game(&self) -> Result<Option<CurrentGame>, QueryError> {
        let url = format!("http://{}/cpursx.ps3", self.ip);

        let body_string: String = ureq::get(url).call()?.into_body().read_to_string()?;

        let reg =
            Regex::new(r"<H2>\s*<a[^>]*>([A-Z]{4}\d{5})</a>\s*<a[^>]*>(.+?)(?:\s+\d+\.\d+)?</a>")?;
        let captures = reg.captures(body_string.as_str());

        if let Some(captures) = captures {
            return Ok(Some(CurrentGame::new(
                captures.get(1).ok_or(QueryError::Capture)?.as_str(), // ID
                captures.get(2).ok_or(QueryError::Capture)?.as_str().trim(), // Game
            )));
        }

        Ok(None)
    }
}
