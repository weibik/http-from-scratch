use std::net::TcpListener;

pub fn run() -> Result<(), String> {
    let listener = TcpListener::bind("127.0.0.1:3000").map_err(|e| e.to_string())?;
    let (_tcp_stream, sock_addr) = listener.accept().map_err(|e| e.to_string())?;
    println!("new client: {sock_addr:?}");
    Ok(())
}
