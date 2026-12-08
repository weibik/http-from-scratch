#[derive(Debug, PartialEq)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

pub fn find_header_end(data: &[u8]) -> Option<usize> {
    let end: &[u8] = b"\r\n\r\n";
    data.windows(4).position(|w| w == end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_header_end_with_happy_path() {
        let text = b"HTTP/1.1 200 OK\r\nA: b\r\n\r\nhello";
        assert_eq!(find_header_end(text), Some(21));
    }

    #[test]
    fn test_find_header_end_unhappy_path() {
        let text = b"HTTP/1.1 200 OK\r\nA: b\r\r\nhello";
        assert_eq!(find_header_end(text), None);
    }
}
