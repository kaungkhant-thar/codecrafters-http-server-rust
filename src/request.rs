use std::io::{BufRead, BufReader, Read};
use std::net::TcpStream;

pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: Vec<String>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn parse(reader: &mut BufReader<&TcpStream>) -> Self {
        let mut request_line = String::new();
        let _ = reader.read_line(&mut request_line);

        let mut parts = request_line.split_whitespace();
        let method = parts.next().unwrap_or("GET").to_string();
        let path = parts.next().unwrap_or("/").to_string();

        let mut headers = Vec::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() || line == "\r\n" {
                break;
            }
            headers.push(line);
        }

        println!("Headers: {:#?}", headers);

        let content_length = get_header_value(&headers, "content-length")
            .parse::<usize>()
            .unwrap_or(0);

        let mut body = vec![0; content_length];
        if content_length > 0 {
            let _ = reader.read_exact(&mut body);
        }

        Request {
            method,
            path,
            headers,
            body,
        }
    }

    pub fn get_header(&self, name: &str) -> String {
        get_header_value(&self.headers, name)
    }

    pub fn supports_encoding(&self, encoding: &str) -> bool {
        let accept = self.get_header("accept-encoding");
        println!("accept: {:#?} encoding: {}", accept, encoding);
        accept.split(',').map(|s| s.trim()).any(|s| s == encoding)
    }
}

fn get_header_value(headers: &[String], name: &str) -> String {
    headers
        .iter()
        .find(|h| h.to_lowercase().starts_with(&name.to_lowercase()))
        .and_then(|h| h.split_once(':'))  // Split at first ":"
        .map(|(_, value)| value.trim())   // Get value part and trim whitespace
        .unwrap_or("")
        .to_string()
}
