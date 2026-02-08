use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::{fs, thread};

fn main() {
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(|| handle_connection(stream));
            }
            Err(e) => eprintln!("Connection error: {}", e),
        }
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut reader = BufReader::new(&stream);
    let (request_line, headers) = parse_request(&mut reader);

    let path = request_line.split_whitespace().nth(1).unwrap_or("/");
    println!("Requested path: {}", path);

    let response = route(path, &headers);
    let _ = stream.write(response.as_bytes());
}

fn parse_request(reader: &mut BufReader<&TcpStream>) -> (String, Vec<String>) {
    let mut request_line = String::new();
    let _ = reader.read_line(&mut request_line);

    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line == "\r\n" {
            break;
        }
        headers.push(line);
    }

    (request_line, headers)
}

fn route(path: &str, headers: &[String]) -> String {
    match path {
        "/" => ok_response(""),
        p if p.starts_with("/echo/") => text_response(&p[6..]),
        p if p.starts_with("/files/") => binary_response(&get_binary_file(&p[7..])),
        "/user-agent" => text_response(&get_header(headers, "user-agent")),
        _ => "HTTP/1.1 404 Not Found\r\n\r\n".to_string(),
    }
}

fn get_binary_file(filename: &str) -> Vec<u8> {
    fs::read(format!("/tmp/{}", filename)).unwrap_or_default()
}
fn get_header(headers: &[String], name: &str) -> String {
    headers
        .iter()
        .find(|h| h.to_lowercase().starts_with(name))
        .and_then(|h| h.split_whitespace().nth(1))
        .unwrap_or("")
        .to_string()
}

fn ok_response(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\n\r\n{}", body)
}

fn text_response(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    )
}

fn binary_response(body: &[u8]) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        String::from_utf8_lossy(body)
    )
}
