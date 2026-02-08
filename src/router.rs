use std::fs;

use crate::request::Request;
use crate::response;

pub fn route(request: &Request, directory: &str) -> String {
    match request.path.as_str() {
        "/" => response::ok(""),
        p if p.starts_with("/echo/") => response::text(&p[6..]),
        p if p.starts_with("/files/") => match get_file(&p[7..], directory) {
            Some(body) => response::binary(&body),
            None => response::not_found(),
        },
        "/user-agent" => response::text(&request.get_header("user-agent")),
        _ => response::not_found(),
    }
}

fn get_file(filename: &str, directory: &str) -> Option<Vec<u8>> {
    fs::read(format!("{}/{}", directory, filename)).ok()
}
