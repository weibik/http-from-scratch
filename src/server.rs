use crate::parser::find_header_end;
use std::io::Read;
use std::net::TcpListener;

pub fn run() -> Result<(), String> {
    let listener = TcpListener::bind("127.0.0.1:3000").map_err(|e| e.to_string())?;
    let (mut stream, sock_addr) = listener.accept().map_err(|e| e.to_string())?;
    println!("new client: {sock_addr:?}");
    let mut buf = [0u8; 1024];
    let mut data: Vec<u8> = Vec::new();
    let pos = loop {
        let n = stream.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("no data found".to_string());
        }
        data.extend_from_slice(&buf[..n]);
        if let Some(pos) = find_header_end(&data) {
            break pos;
        }

        if data.len() > 8192 {
            return Err("data bigger than expected value".to_string());
        }
    };
    let text = String::from_utf8_lossy(&data[..pos]);
    println!("bytes: {text:?}");
    Ok(())
}
