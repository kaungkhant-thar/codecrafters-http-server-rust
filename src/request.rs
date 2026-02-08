use std::io::{BufRead, BufReader};
use std::net::TcpStream;

pub struct Request {
    pub path: String,
    pub headers: Vec<String>,
}

impl Request {
    pub fn parse(reader: &mut BufReader<&TcpStream>) -> Self {
        let mut request_line = String::new();
        let _ = reader.read_line(&mut request_line);

        let path = request_line
            .split_whitespace()
            .nth(1)
            .unwrap_or("/")
            .to_string();

        let mut headers = Vec::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() || line == "\r\n" {
                break;
            }
            headers.push(line);
        }

        Request { path, headers }
    }

    pub fn get_header(&self, name: &str) -> String {
        self.headers
            .iter()
            .find(|h| h.to_lowercase().starts_with(name))
            .and_then(|h| h.split_whitespace().nth(1))
            .unwrap_or("")
            .to_string()
    }
}
