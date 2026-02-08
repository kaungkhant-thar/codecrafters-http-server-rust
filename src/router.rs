use std::fs;

use crate::request::Request;
use crate::response;

pub fn route(request: &Request, directory: &str) -> String {
    match request.path.as_str() {
        "/" => response::ok(""),
        p if p.starts_with("/echo/") => {
            let encoding = if request.supports_encoding("gzip") {
                "gzip"
            } else {
                ""
            };
            println!(
                "support gzip: {}, encoding: {}",
                request.supports_encoding("gzip"),
                encoding
            );
            response::text(&p[6..], encoding)
        }
        p if p.starts_with("/files/") => handle_files(request, &p[7..], directory),
        "/user-agent" => response::text(
            &request.get_header("user-agent"),
            &request.get_header("Accept-Encoding"),
        ),
        _ => response::not_found(),
    }
}

fn handle_files(request: &Request, filename: &str, directory: &str) -> String {
    match request.method.as_str() {
        "GET" => match get_file(filename, directory) {
            Some(body) => response::binary(&body),
            None => response::not_found(),
        },
        "POST" => match create_file(filename, directory, &request.body) {
            Ok(_) => response::created(),
            Err(_) => response::not_found(),
        },
        _ => response::not_found(),
    }
}

fn get_file(filename: &str, directory: &str) -> Option<Vec<u8>> {
    fs::read(format!("{}/{}", directory, filename)).ok()
}

fn create_file(filename: &str, directory: &str, content: &[u8]) -> std::io::Result<()> {
    fs::write(format!("{}/{}", directory, filename), content)
}
