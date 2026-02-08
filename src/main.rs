mod request;
mod response;
mod router;

use std::env;
use std::io::{BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;

use request::Request;
use router::route;

fn main() {
    let directory = parse_directory_arg();
    let directory = Arc::new(directory);

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let dir = Arc::clone(&directory);
                println!("New connection received.");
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
    loop {
        let mut reader = BufReader::new(&stream);
        let request = Request::parse(&mut reader);

        let response = route(&request, directory);
        let _ = stream.write_all(&response);

        if request.get_header("connection") == "close" {
            println!("Connection closed!");
            let _ = stream.write_all(&response::close_connection());
            break;
        }
    }
}
