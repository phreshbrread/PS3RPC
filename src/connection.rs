use crate::CurrentGame;
use std::net::Ipv4Addr;

// TODO: Connection struct
pub struct EmptyConnection;
pub struct PsConnection {
    game: Option<CurrentGame>,
}

// pub fn establish_connection(
//     ip: &Ipv4Addr,
// ) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
//     let url = format!(
//         "http://{}/notify.ps3mapi?msg=Rich+Presence+connection+established&icon=0&snd=",
//         ip
//     );
//
//     let response = ureq::get(url).call()?;
//
//     return Ok(response);
// }
