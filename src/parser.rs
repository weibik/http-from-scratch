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

pub fn parse_status_line(line: &str) -> Result<u16, String> {
    let mut parts = line.splitn(3, ' ');
    let _version = parts.next().ok_or("invalid line".to_string())?;
    let code = parts
        .next()
        .ok_or("invalid line".to_string())?
        .parse::<u16>()
        .map_err(|e| e.to_string())?;
    Ok(code)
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

    #[test]
    fn test_proper_status_code() {
        let text = "HTTP/1.1 404 Not Found";
        assert_eq!(parse_status_line(text), Ok(404));
    }

    #[test]
    fn test_missing_status_code() {
        let text = "HTTP/1.1";
        assert!(parse_status_line(text).is_err());
    }
    #[test]
    fn test_invalid_status_code() {
        let text = "HTTP/1.1 abc OK";
        assert!(parse_status_line(text).is_err());
    }
}
