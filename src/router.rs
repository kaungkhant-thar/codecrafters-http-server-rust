use std::fs;

use crate::request::Request;
use crate::response;

pub fn route(request: &Request, directory: &str) -> Vec<u8> {
    let keep_alive = request.get_header("connection") != "close";

    match request.path.as_str() {
        "/" => response::ok("", keep_alive),
        p if p.starts_with("/echo/") => {
            let use_gzip = request.supports_encoding("gzip");
            response::text(&p[6..], use_gzip, keep_alive)
        }
        p if p.starts_with("/files/") => handle_files(request, &p[7..], directory, keep_alive),
        "/user-agent" => response::text(&request.get_header("user-agent"), false, keep_alive),
        _ => response::not_found(keep_alive),
    }
}

fn handle_files(request: &Request, filename: &str, directory: &str, keep_alive: bool) -> Vec<u8> {
    match request.method.as_str() {
        "GET" => match get_file(filename, directory) {
            Some(body) => response::binary(&body, keep_alive),
            None => response::not_found(keep_alive),
        },
        "POST" => match create_file(filename, directory, &request.body) {
            Ok(_) => response::created(keep_alive),
            Err(_) => response::not_found(keep_alive),
        },
        _ => response::not_found(keep_alive),
    }
}

fn get_file(filename: &str, directory: &str) -> Option<Vec<u8>> {
    fs::read(format!("{}/{}", directory, filename)).ok()
}

fn create_file(filename: &str, directory: &str, content: &[u8]) -> std::io::Result<()> {
    fs::write(format!("{}/{}", directory, filename), content)
}
