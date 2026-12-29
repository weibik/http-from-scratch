mod client;
mod parser;
mod router;
mod server;
mod url;

fn main() {
    // match client::get("http://example.com") {
    //     Ok(bytes) => println!("{}", String::from_utf8_lossy(&bytes)),
    //     Err(e) => println!("err: {}", e),
    // }
    if let Err(e) = server::run() {
        println!("{e}");
    }
}
