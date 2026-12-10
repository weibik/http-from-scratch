#[derive(Debug, PartialEq)]
pub struct Url {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub path: String,
    pub query: Vec<(String, String)>,
}

fn parse_query(text: &str) -> Result<Vec<(String, String)>, String> {
    if text.is_empty() {
        return Ok(vec![]);
    }
    let mut result = Vec::new();

    for piece in text.split('&') {
        let (key, value) = match piece.split_once('=') {
            Some((k, v)) => (k, v),
            None => (piece, ""),
        };
        let key = percent_decode(key)?;
        let value = percent_decode(value)?;
        result.push((key, value));
    }
    Ok(result)
}

fn percent_decode(text: &str) -> Result<String, String> {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err("truncated escape".to_string());
            }
            let high = (bytes[i + 1] as char)
                .to_digit(16)
                .ok_or("invalid hex".to_string())?;
            let low = (bytes[i + 2] as char)
                .to_digit(16)
                .ok_or("invalid hex".to_string())?;
            let byte = (high * 16 + low) as u8;
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| "invalid utf-8".to_string())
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

    if host.is_empty() {
        return Err("missing host".to_string());
    }

    let port: u16 = match port_text {
        Some(p) => p.parse::<u16>().map_err(|_| "invalid port".to_string())?,
        None => match scheme {
            "http" => 80,
            "https" => 443,
            _ => return Err("unsupported scheme".to_string()),
        },
    };

    let query = parse_query(query_text)?;

    let u = Url {
        scheme: scheme.to_string(),
        host: host.to_string(),
        port,
        path: path.to_string(),
        query,
    };
    Ok(u)
}

#[cfg(test)]
mod tests {
    use crate::parser::parse_response;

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
        let q = parse_query("a=1&b=2").unwrap();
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
        let q = parse_query("").unwrap();
        assert!(q.is_empty());
    }

    #[test]
    fn query_string_without_question_mark() {
        let q = parse_query("debug").unwrap();
        assert_eq!(q, vec![("debug".to_string(), "".to_string())]);
    }

    #[test]
    fn query_string_with_encoding() {
        let q = parse_query("q=cats%26dogs").unwrap();
        assert_eq!(q, vec![("q".to_string(), "cats&dogs".to_string())]);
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

    #[test]
    fn parse_url_with_invalid_query() {
        let res = parse_url("http://example.com/?q=%ZZ");
        assert_eq!(res, Err("invalid hex".to_string()));
    }

    #[test]
    fn percent_decode_a_b() {
        assert_eq!(percent_decode("a%2Fb"), Ok("a/b".to_string()));
    }

    #[test]
    fn percent_decode_c5_9b() {
        assert_eq!(percent_decode("%C5%9B"), Ok("ś".to_string()));
    }

    #[test]
    fn percent_decode_hello() {
        assert_eq!(percent_decode("hello"), Ok("hello".to_string()));
    }

    #[test]
    fn percent_decode_percent() {
        let res = percent_decode("%");
        assert!(res.is_err());
    }

    #[test]
    fn percent_decode_percent_z_z() {
        let res = percent_decode("%ZZ");
        assert!(res.is_err());
    }

    #[test]
    fn percent_decode_multibyte_after_percent() {
        assert!(percent_decode("%aé").is_err());
    }

    #[test]
    fn allegro_url_basic() {
        let input = "https://allegro.pl/produkt/kapcie-krowa-smieszne-cieple-miekkie-pluszowe-wsuwane-pelne-czarne-biale-38-9e03a321-cc0f-41d7-a52f-61bc8f15f03f?offerId=18946687062&utm_source=google&utm_medium=product-carousel&utm_campaign=product-listing&utm_content=%2Flisting%3Fstring%3D%25C5%259Bmieszne%2520kapcie%2520koty";
        let url = parse_url(input).unwrap();

        assert_eq!(url.scheme, "https");
        assert_eq!(url.host, "allegro.pl");
        assert_eq!(url.port, 443);
        assert!(url.path.starts_with("/produkt/kapcie-krowa"));
        assert_eq!(url.query.len(), 5);

        let offer = url.query.iter().find(|p| p.0 == "offerId").unwrap();
        assert_eq!(offer.1, "18946687062");

        let content = url.query.iter().find(|p| p.0 == "utm_content").unwrap();
        assert_eq!(content.1, "/listing?string=%C5%9Bmieszne%20kapcie%20koty");
    }

    #[test]
    fn empty_input_is_err() {
        assert_eq!(parse_url(""), Err("missing scheme".to_string()));
    }

    #[test]
    fn empty_host_is_err() {
        assert_eq!(parse_url("http://"), Err("missing host".to_string()));
    }
    #[test]
    fn empty_host_with_port_is_err() {
        assert_eq!(parse_url("http://:80"), Err("missing host".to_string()));
    }
    #[test]
    fn too_big_host_is_err() {
        assert_eq!(
            parse_url("http://host:99999"),
            Err("invalid port".to_string())
        );
    }

    #[test]
    fn empty_query_is_ok() {
        let url = parse_url("http://host?").unwrap();
        assert_eq!(url.host, "host");
        assert!(url.query.is_empty());
    }

    #[test]
    fn lone_percent_in_query_is_err() {
        assert_eq!(
            parse_url("http://host/path?q=%"),
            Err("truncated escape".to_string())
        );
    }
}
