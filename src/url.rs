#[derive(Debug, PartialEq)]
pub struct Url {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub path: String,
    pub query: Vec<(String, String)>,
}

fn parse_query(text: &str) -> Vec<(String, String)> {
    if text.is_empty() {
        return vec![];
    }
    let mut result = Vec::new();

    for piece in text.split('&') {
        let (key, value) = match piece.split_once('=') {
            Some((k, v)) => (k, v),
            None => (piece, ""),
        };
        result.push((key.to_string(), value.to_string()));
    }
    result
}

pub fn parse_url(input: &str) -> Result<Url, String> {
    let (scheme, rest) = input
        .split_once("://")
        .ok_or("missing scheme".to_string())?;

    let (rest, query_text) = match rest.split_once('?') {
        Some((r, q)) => (r, q),
        None => (rest, ""),
    };

    let (host, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };

    let (host, port_text) = match host.split_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (host, None),
    };
    let port: u16 = match port_text {
        Some(p) => p.parse::<u16>().map_err(|_| "invalid port".to_string())?,
        None => match scheme {
            "http" => 80,
            "https" => 443,
            _ => return Err("unsupported scheme".to_string()),
        },
    };

    let u = Url {
        scheme: scheme.to_string(),
        host: host.to_string(),
        port,
        path: path.to_string(),
        query: parse_query(query_text),
    };
    Ok(u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_url_struct() {
        let u = Url {
            scheme: "http".to_string(),
            host: "example.com".to_string(),
            port: 80,
            path: "/".to_string(),
            query: vec![],
        };
        assert_eq!(u.host, "example.com");
    }

    #[test]
    fn parses_scheme() {
        let u = parse_url("http://example.com").unwrap();
        assert_eq!(u.scheme, "http");
    }

    #[test]
    fn missing_scheme_is_err() {
        let res = parse_url("example.com");
        assert!(res.is_err())
    }

    #[test]
    fn host_and_path() {
        let res = parse_url("http://example.com/index.html").unwrap();
        assert_eq!(res.host, "example.com");
        assert_eq!(res.path, "/index.html");
    }

    #[test]
    fn host_and_path_without_params() {
        let res = parse_url("http://example.com").unwrap();
        assert_eq!(res.host, "example.com");
        assert_eq!(res.path, "/");
    }

    #[test]
    fn host_and_port() {
        let res = parse_url("http://localhost:3000/").unwrap();
        assert_eq!(res.host, "localhost");
        assert_eq!(res.port, 3000);
    }
    #[test]
    fn default_http_port() {
        let res = parse_url("http://example.com").unwrap();
        assert_eq!(res.host, "example.com");
        assert_eq!(res.port, 80);
    }
    #[test]
    fn default_https_port() {
        let res = parse_url("https://example.com").unwrap();
        assert_eq!(res.host, "example.com");
        assert_eq!(res.port, 443);
    }
    #[test]
    fn wrong_port() {
        let res = parse_url("http://example.com:abc/");
        assert!(res.is_err())
    }

    #[test]
    fn query_two_pairs() {
        let q = parse_query("a=1&b=2");
        assert_eq!(
            q,
            vec![
                ("a".to_string(), "1".to_string()),
                ("b".to_string(), "2".to_string())
            ]
        );
    }

    #[test]
    fn query_empty_string() {
        let q = parse_query("");
        assert_eq!(q, vec![]);
    }

    #[test]
    fn query_string_without_question_mark() {
        let q = parse_query("debug");
        assert_eq!(q, vec![("debug".to_string(), "".to_string())]);
    }

    #[test]
    fn url_with_query_and_path() {
        let url = parse_url("http://example.com/search?q=rust&page=2").unwrap();
        assert_eq!(url.path, "/search");
        assert_eq!(
            url.query,
            vec![
                ("q".to_string(), "rust".to_string()),
                ("page".to_string(), "2".to_string())
            ]
        );
    }
}
