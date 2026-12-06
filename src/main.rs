mod client;
mod url;

fn main() {
    match client::get("http://localhost:9") {
        Ok(bytes) => println!("{:?}", bytes.len()),
        Err(e) => println!("err: {}", e),
    }
}
