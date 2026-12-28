use crate::url::parse_url;
use std::io::Read;
use std::io::Write;
use std::net::TcpStream;

pub fn get(url: &str) -> Result<Vec<u8>, String> {
    let parsed = parse_url(url)?;
    let mut stream =
        TcpStream::connect((parsed.host.as_str(), parsed.port)).map_err(|e| e.to_string())?;
    let host_header = if parsed.port == 80 {
        parsed.host.clone()
    } else {
        format!("{}:{}", parsed.host, parsed.port)
    };

    let request = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        parsed.path.as_str(),
        host_header
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}
