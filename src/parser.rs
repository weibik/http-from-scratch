#[derive(Debug, PartialEq)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

#[derive(Debug, PartialEq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub version: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

pub fn parse_request_line(line: &str) -> Result<(String, String, String), String> {
    let parts: Vec<&str> = line.split(' ').collect();
    if parts.len() != 3 {
        return Err("issue with parsing request line".to_string());
    }
    Ok((
        parts[0].to_string(),
        parts[1].to_string(),
        parts[2].to_string(),
    ))
}

pub fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Unknown",
    }
}

pub fn parse_request(data: &[u8]) -> Result<Request, String> {
    let text = std::str::from_utf8(data).map_err(|e| e.to_string())?;
    let (request_line, header_text) = text.split_once("\r\n").ok_or("invalid text".to_string())?;
    let (method, path, version) = parse_request_line(request_line)?;
    let headers = parse_headers(header_text)?;
    let body = Vec::new();
    // let body_index = pos + 4

    Ok(Request {
        method,
        path,
        version,
        headers,
        body,
    })
}

pub fn find_header_end(data: &[u8]) -> Option<usize> {
    let end: &[u8] = b"\r\n\r\n";
    data.windows(4).position(|w| w == end)
}

pub fn parse_headers(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut headers = Vec::new();
    for line in text.lines() {
        let (name, value) = line.split_once(':').ok_or("invalid text".to_string())?;
        headers.push((name.trim().to_string(), value.trim().to_string()));
    }
    Ok(headers)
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

pub fn parse_response(data: &[u8]) -> Result<Response, String> {
    let index = find_header_end(data).ok_or("could not find response index")?;
    let head = &data[..index];
    let body = &data[index + 4..];
    let head = std::str::from_utf8(head).map_err(|e| e.to_string())?;
    let (status_line, header_text) = head.split_once("\r\n").unwrap_or((head, ""));
    let status = parse_status_line(status_line)?;
    let headers = parse_headers(header_text)?;

    let is_chunked = find_header(&headers, "Transfer-Encoding")
        .is_some_and(|v| v.eq_ignore_ascii_case("chunked"));

    let body: Vec<u8> = if is_chunked {
        decode_chunked(body)?
    } else {
        match find_header(&headers, "Content-Length") {
            Some(value) => {
                let n = value.parse::<usize>().map_err(|e| e.to_string())?;
                if body.len() < n {
                    return Err("body is truncated".to_string());
                }
                body[..n].to_vec()
            }
            None => body.to_vec(),
        }
    };
    Ok(Response {
        status,
        headers,
        body,
    })
}

// signature has two & inputs and one & output. Rust doesn't know which input the output borrows from.
// fix: 'a means: "the returned &str lives as long as headers". It does not depend on name
pub fn find_header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    for pair in headers.iter() {
        if pair.0.eq_ignore_ascii_case(name) {
            return Some(pair.1.as_str());
        }
    }
    None
}

pub fn parse_chunk_size(line: &str) -> Result<usize, String> {
    usize::from_str_radix(line, 16).map_err(|e| e.to_string())
}

pub fn find_crlf(data: &[u8]) -> Option<usize> {
    let end: &[u8] = b"\r\n";
    data.windows(2).position(|w| w == end)
}

pub fn decode_chunked(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut pos = 0;
    let mut out: Vec<u8> = Vec::new();

    loop {
        let rest = &data[pos..];
        let index = find_crlf(rest).ok_or("\r\n missing".to_string())?;
        let size_line = &rest[..index];
        let size_text = std::str::from_utf8(size_line).map_err(|e| e.to_string())?;
        let size = parse_chunk_size(size_text)?;
        if size == 0 {
            return Ok(out);
        }

        let data_start = pos + index + 2;
        let remaining = data.len() - data_start;
        if remaining < size.saturating_add(2) {
            return Err("truncated chunk".to_string());
        }
        let data_end = data_start + size;
        out.extend_from_slice(&data[data_start..data_end]);
        pos = data_end + 2;
    }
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

    #[test]
    fn test_parse_valid_headers() {
        let text = "A: b\r\nContent-Length: 5";
        assert_eq!(
            parse_headers(text),
            Ok(vec![
                ("A".to_string(), "b".to_string()),
                ("Content-Length".to_string(), "5".to_string()),
            ])
        );
    }

    #[test]
    fn test_parse_invalid_headers() {
        let text = "bad line";
        assert!(parse_headers(text).is_err());
    }

    #[test]
    fn test_parse_headers_with_more_colons() {
        let text = "Host: example.com:80";
        assert_eq!(
            parse_headers(text),
            Ok(vec![("Host".to_string(), "example.com:80".to_string())])
        );
    }

    #[test]
    fn test_parse_empty_headers() {
        assert_eq!(parse_headers(""), Ok(vec![]));
    }

    #[test]
    fn test_parse_valid_response() {
        let text = b"HTTP/1.1 200 OK\r\nA: b\r\n\r\nhello";
        assert_eq!(
            parse_response(text),
            Ok(Response {
                status: 200,
                headers: vec![("A".to_string(), "b".to_string())],
                body: b"hello".to_vec(),
            })
        );
    }

    #[test]
    fn test_parse_response_with_status_only() {
        let text = b"HTTP/1.1 200 OK\r\n\r\n";
        let response = parse_response(text).unwrap();
        assert_eq!(response.status, 200);
        assert!(response.headers.is_empty());
        assert!(response.body.is_empty());
    }

    #[test]
    fn test_parse_response_without_blank_line() {
        let text = b"HTTP/1.1 200 OK\r\nA: b\r\n";
        assert!(parse_response(text).is_err());
    }

    #[test]
    fn test_parse_response_with_binary_body() {
        let text = b"HTTP/1.1 200 OK\r\n\r\n\xFF\x00\xFE";
        let response = parse_response(text).unwrap();
        assert_eq!(response.body, vec![0xFF, 0x00, 0xFE]);
    }

    #[test]
    fn test_find_header_ignores_case() {
        let headers = vec![
            ("Content-Type".to_string(), "text/html".to_string()),
            ("content-length".to_string(), "5".to_string()),
        ];
        assert_eq!(find_header(&headers, "Content-Length"), Some("5"));
    }

    #[test]
    fn test_find_header_missing() {
        let headers = vec![("Content-Type".to_string(), "text/html".to_string())];
        assert_eq!(find_header(&headers, "Host"), None);
    }

    #[test]
    fn test_parse_proper_body() {
        let text = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello";
        let response = parse_response(text).unwrap();
        assert_eq!(response.body, b"hello".to_vec());
    }

    #[test]
    fn test_parse_truncated_body() {
        let text = b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nhello";
        assert!(parse_response(text).is_err());
    }

    #[test]
    fn test_parse_longer_body() {
        let text = b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nhello";
        let response = parse_response(text).unwrap();
        assert_eq!(response.body, b"hel".to_vec());
    }

    #[test]
    fn test_parse_invalid_content_length() {
        let text = b"HTTP/1.1 200 OK\r\nContent-Length: abc\r\n\r\nhello";
        assert!(parse_response(text).is_err());
    }

    #[test]
    fn test_parse_body_without_content_length() {
        let text = b"HTTP/1.1 200 OK\r\n\r\nhello";
        let response = parse_response(text).unwrap();
        assert_eq!(response.body, b"hello".to_vec());
    }

    #[test]
    fn test_parse_chunk_size_with_only_nums() {
        let text = "241";
        assert_eq!(parse_chunk_size(text), Ok(577));
    }

    #[test]
    fn test_parse_chunk_size_zero() {
        let text = "0";
        assert_eq!(parse_chunk_size(text), Ok(0));
    }

    #[test]
    fn test_parse_chunk_size_with_letter() {
        let text = "1a";
        assert_eq!(parse_chunk_size(text), Ok(26));
    }

    #[test]
    fn test_parse_chunk_size_with_letter_outside_hex() {
        let text = "xyz";
        assert!(parse_chunk_size(text).is_err());
    }

    // #[test]
    // fn test_parse_chunk_size_with_space() {
    //     let text = " 241";
    //     assert_eq!(parse_chunk_size(text), Ok(577));
    // }

    #[test]
    fn test_find_crlf() {
        let text = b"241\r\nabc";
        assert_eq!(find_crlf(text), Some(3));
    }

    #[test]
    fn test_find_crlf_none() {
        let text = b"abc";
        assert_eq!(find_crlf(text), None);
    }

    #[test]
    fn test_decode_chunked_zero_chunk() {
        assert_eq!(decode_chunked(b"0\r\n\r\n"), Ok(vec![]));
    }

    #[test]
    fn test_decode_chunked_bad_hex() {
        assert!(decode_chunked(b"zz\r\n").is_err());
    }

    #[test]
    fn test_decode_chunked_no_crlf() {
        assert!(decode_chunked(b"5").is_err());
    }

    #[test]
    fn test_decode_chunked_one_chunk() {
        assert_eq!(
            decode_chunked(b"5\r\nhello\r\n0\r\n\r\n"),
            Ok(b"hello".to_vec())
        );
    }

    #[test]
    fn test_decode_chunked_truncated_chunk() {
        assert!(decode_chunked(b"5\r\nhel").is_err());
    }

    #[test]
    fn test_decode_chunked_huge_size() {
        assert!(decode_chunked(b"ffffffffffffffff\r\n").is_err());
    }

    #[test]
    fn test_decode_chunked_two_chunks() {
        assert_eq!(
            decode_chunked(b"3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n"),
            Ok(b"abcde".to_vec())
        );
    }

    #[test]
    fn test_decode_chunked_no_final_chunk() {
        assert!(decode_chunked(b"5\r\nhello\r\n").is_err());
    }

    #[test]
    fn test_full_example() {
        let bytes = std::fs::read("samples/example_com.txt").unwrap();
        let result = parse_response(&bytes).unwrap();
        assert_eq!(result.status, 200);
        assert!(!result.body.starts_with(b"241"));
        assert!(result.body.starts_with(b"<!doctype html>"));
        assert_eq!(result.body.len(), 577);
    }

    #[test]
    fn test_parse_chunked_response() {
        let text = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n";
        let response = parse_response(text).unwrap();
        assert_eq!(response.body, b"hello".to_vec());
    }

    #[test]
    fn test_parse_chunked_response_truncated() {
        let text = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n";
        assert!(parse_response(text).is_err());
    }

    #[test]
    fn parse_request_line_valid() {
        assert_eq!(
            parse_request_line("GET / HTTP/1.1"),
            Ok(("GET".to_string(), "/".to_string(), "HTTP/1.1".to_string()))
        );
    }

    #[test]
    fn parse_request_line_missing_version() {
        assert!(parse_request_line("GET /").is_err());
    }

    #[test]
    fn parse_request_valid() {
        let result = parse_request(b"GET / HTTP/1.1\r\nHost: localhost:3000");
        assert_eq!(
            result,
            Ok(Request {
                method: "GET".to_string(),
                path: "/".to_string(),
                version: "HTTP/1.1".to_string(),
                headers: vec![("Host".to_string(), "localhost:3000".to_string())],
                body: Vec::new(),
            })
        );
    }

    #[test]
    fn parse_request_two_headers() {
        let result = parse_request(b"POST /x HTTP/1.1\r\nHost: a\r\nContent-Length: 5").unwrap();
        assert_eq!(result.method, "POST");
        assert_eq!(result.path, "/x");
        assert_eq!(result.headers.len(), 2);
    }

    #[test]
    fn parse_request_no_crlf() {
        assert!(parse_request(b"GET / HTTP/1.1").is_err());
    }

    #[test]
    fn parse_request_bad_request_line() {
        assert!(parse_request(b"GET /\r\nHost: a").is_err());
    }

    #[test]
    fn gives_reason_phrase() {
        assert_eq!(reason_phrase(200), "OK");
        assert_eq!(reason_phrase(404), "Not Found");
        assert_eq!(reason_phrase(999), "Unknown");
    }
}
