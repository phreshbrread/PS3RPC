use regex::Regex;
use std::{fmt, net::Ipv4Addr};

use crate::error::QueryError;

// TODO: Maybe create an explicit type for ID? Might be overkill though
#[derive(Debug)]
pub struct CurrentGame {
    id: Box<str>,
    name: Box<str>,
}

impl CurrentGame {
    // Function accepts any types that can be implicitly converted to a Box<str>
    pub fn new<T: Into<Box<str>>>(id: T, name: T) -> Self {
        CurrentGame {
            id: id.into(),
            name: name.into(),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for CurrentGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

        // Reset connection status on fail
        if let Err(err) = ureq::get(url).call() {
            self.connected = false;
            return Err(err);
        }

        self.connected = true;

        return Ok(());
    }

    pub fn query_game(&mut self) -> Result<Option<CurrentGame>, QueryError> {
        self.connected = false;

        let url = format!("http://{}/cpursx.ps3", self.ip);

        let body_string: String = ureq::get(url).call()?.into_body().read_to_string()?;

        let reg =
            Regex::new(r"<H2>\s*<a[^>]*>([A-Z]{4}\d{5})</a>\s*<a[^>]*>(.+?)(?:\s+\d+\.\d+)?</a>")?;
        let captures = reg.captures(body_string.as_str());

        if let Some(captures) = captures {
            self.connected = true;
            return Ok(Some(CurrentGame::new(
                captures.get(1).ok_or(QueryError::Capture)?.as_str(), // ID
                captures.get(2).ok_or(QueryError::Capture)?.as_str().trim(), // Game
            )));
        }

        self.connected = true;
        Ok(None)
    }
}
