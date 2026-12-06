use crate::url::parse_url;

mod url;

fn main() {
    match parse_url("http://example.com") {
        Ok(url) => println!("{:?}", url),
        Err(e) => println!("err: {}", e),
    };
}
