use std::io::{BufRead, BufReader, Write};
#[allow(unused_imports)]
use std::net::TcpListener;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut reader = BufReader::new(&stream);
                let mut buffer = String::new();

                reader.read_line(&mut buffer).unwrap();

                let parts: Vec<&str> = buffer.split_whitespace().collect();
                let path = parts[1];

                println!("Requested path: {:#?} path: {}", parts, path);
                if path == "/" {
                    let response = "HTTP/1.1 200 OK\r\n\r\n";
                    stream.write(response.as_bytes()).unwrap();
                } else if path.contains("/echo") {
                    let echo = path.split("/").last().unwrap();
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
                        echo.len(),
                        echo
                    );
                    stream.write(response.as_bytes()).unwrap();
                } else {
                    let response = "HTTP/1.1 404 Not Found\r\n\r\n";
                    stream.write(response.as_bytes()).unwrap();
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
