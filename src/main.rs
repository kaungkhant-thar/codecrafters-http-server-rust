use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::{fs, thread};

fn main() {
    println!("Logs from your program will appear here!");

    let directory = parse_directory_arg();
    let directory = Arc::new(directory);

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let dir = Arc::clone(&directory);
                thread::spawn(move || handle_connection(stream, &dir));
            }
            Err(e) => eprintln!("Connection error: {}", e),
        }
    }
}

fn parse_directory_arg() -> String {
    let args: Vec<String> = env::args().collect();

    let position = args.iter().position(|arg| arg == "--directory");

    match position {
        Some(i) => args[i + 1].clone(),
        None => "/tmp".to_string(),
    }
}

fn handle_connection(mut stream: TcpStream, directory: &str) {
    let mut reader = BufReader::new(&stream);
    let (request_line, headers) = parse_request(&mut reader);

    let path = request_line.split_whitespace().nth(1).unwrap_or("/");
    println!("Requested path: {}", path);

    let response = route(path, &headers, directory);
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

fn route(path: &str, headers: &[String], directory: &str) -> String {
    match path {
        "/" => ok_response(""),
        p if p.starts_with("/echo/") => text_response(&p[6..]),
        p if p.starts_with("/files/") => match get_binary_file(&p[7..], directory) {
            Some(body) => binary_response(&body),
            None => not_found_response(),
        },
        "/user-agent" => text_response(&get_header(headers, "user-agent")),
        _ => not_found_response(),
    }
}

fn get_binary_file(filename: &str, directory: &str) -> Option<Vec<u8>> {
    fs::read(format!("{}/{}", directory, filename)).ok()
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

fn not_found_response() -> String {
    "HTTP/1.1 404 Not Found\r\n\r\n".to_string()
}
