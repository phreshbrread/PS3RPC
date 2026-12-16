use std::io::Read;
use ureq::http::Response;

use crate::CurrentGame;
use regex::Regex;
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
pub fn query_game_cpursx(ip: &Ipv4Addr) -> Result<Option<CurrentGame>, ureq::Error> {
    let url = format!("http://{}/cpursx.ps3", ip);
    //let body_string: String = ureq::get(url).call()?.into_body().read_to_string()?;
    //dbg!(&body_string);

    let mut buf: String = String::new();
    std::fs::File::open("src/example-cpursx-ingame")
        .unwrap()
        .read_to_string(&mut buf)
        .unwrap();
    let reg = Regex::new(r"<H2>\s*<a[^>]*>([A-Z]{4}\d{5})</a>\s*<a[^>]*>(.+?)(?:\s+\d+\.\d+)?</a>")
        .unwrap();
    let captures = reg.captures(buf.as_str());
    dbg!(&captures);

    match captures {
        Some(captures) => {
            let game_id = captures.get(1).unwrap().as_str().to_string();
            let game_name = captures.get(2).unwrap().as_str().trim().to_string();
            //dbg!(game_id);
            //dbg!(game_name);
            //todo!("Return CurrentGame");
            Ok(Some(CurrentGame::new(&game_id, &game_name)))
        }
        None => Ok(None),
    }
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
