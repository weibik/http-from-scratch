use std::io::Read;
use std::net::TcpListener;

pub fn run() -> Result<(), String> {
    let listener = TcpListener::bind("127.0.0.1:3000").map_err(|e| e.to_string())?;
    let (mut stream, sock_addr) = listener.accept().map_err(|e| e.to_string())?;
    println!("new client: {sock_addr:?}");
    let mut buf = [0u8; 1024];
    let num_of_bytes = stream.read(&mut buf).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&buf[..num_of_bytes]);
    println!("{num_of_bytes} bytes: {text:?}");
    Ok(())
}
