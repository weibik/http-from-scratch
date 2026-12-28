use crate::parser::{Request, find_header, find_header_end, parse_request};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn write_response(stream: &mut TcpStream, status_line: &str, body: &str) -> Result<(), String> {
    let response = format!(
        "HTTP/1.1 {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status_line,
        body.len(),
        body,
    );
    stream
        .write_all(response.as_bytes())
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn handle(stream: &mut TcpStream) -> Result<Request, String> {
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
    let mut request = parse_request(&data[..pos])?;
    let content_length = find_header(&request.headers, "Content-Length");
    let length: usize = match content_length {
        Some(value) => value.parse::<usize>().map_err(|e| e.to_string())?,
        None => 0,
    };
    if length > 1_000_000 {
        return Err("size too big".to_string());
    }

    let body_start = pos + 4;
    let needed = body_start + length;
    while data.len() < needed {
        let n = stream.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("body is truncated".to_string());
        }
        data.extend_from_slice(&buf[..n]);
    }
    request.body = data[body_start..needed].to_vec();
    Ok(request)
}

fn serve(stream: &mut TcpStream) {
    match handle(stream) {
        Ok(request) => {
            println!("{request:?}");
            if let Err(write_err) = write_response(stream, "200 OK", "hello") {
                println!("write err: {write_err}");
            }
        }
        Err(e) => {
            println!("err: {e}");
            if let Err(write_err) = write_response(stream, "400 Bad Request", &e) {
                println!("write err: {write_err}");
            }
        }
    }
}

pub fn run() -> Result<(), String> {
    let listener = TcpListener::bind("127.0.0.1:3000").map_err(|e| e.to_string())?;

    for item in listener.incoming() {
        if let Ok(mut stream) = item {
            serve(&mut stream);
        }
    }

    Ok(())
}
