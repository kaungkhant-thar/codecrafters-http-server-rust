use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

fn main() {
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => handle_connection(stream),
            Err(e) => eprintln!("Connection error: {}", e),
        }
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut reader = BufReader::new(&stream);
    let mut request_line = String::new();

    if reader.read_line(&mut request_line).is_err() {
        return;
    }
    println!("Request Line: {}", request_line);

    let path = request_line.split_whitespace().nth(1).unwrap_or("/");

    println!("Requested path: {}", path);

    let response = match path {
        "/" => "HTTP/1.1 200 OK\r\n\r\n".to_string(),
        p if p.starts_with("/echo/") => {
            let echo = &p[6..]; // Skip "/echo/"
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
                echo.len(),
                echo
            )
        }
        p if p == "/user-agent" => {
            let mut user_agent = String::new();

            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() || line == "\r\n" {
                    break;
                }

                if line.to_lowercase().starts_with("user-agent") {
                    user_agent = line.split_whitespace().nth(1).unwrap().to_string();
                }
            }

            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
                user_agent.len(),
                user_agent
            )
        }
        _ => "HTTP/1.1 404 Not Found\r\n\r\n".to_string(),
    };

    let _ = stream.write(response.as_bytes());
}
