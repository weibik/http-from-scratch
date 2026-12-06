mod client;
mod url;

fn main() {
    match client::get("http://example.com") {
        Ok(bytes) => println!("{:?}", bytes.len()),
        Err(e) => println!("err: {}", e),
    }
}
