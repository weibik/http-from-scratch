use crate::url::parse_url;
use std::net::TcpStream;

pub fn get(url: &str) -> Result<Vec<u8>, String> {
    // 1. parse the url with `?`
    let parsed = parse_url(url)?;
    // 2. connect with TcpStream::connect((host, port)), map the error to a String, `?
    TcpStream::connect((parsed.host.as_str(), parsed.port)).map_err(|e| e.to_string())?;
    // 3. println!("connected");
    println!("connected");
    // 4. return Ok(Vec::new())
    Ok(Vec::new())
}
