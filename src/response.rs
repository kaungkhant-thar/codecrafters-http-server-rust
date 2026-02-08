use flate2::Compression;
use flate2::write::GzEncoder;
use std::io::Write;

pub fn ok(body: &str) -> Vec<u8> {
    format!("HTTP/1.1 200 OK\r\n\r\n{}", body).into_bytes()
}

pub fn text(body: &str, use_gzip: bool) -> Vec<u8> {
    if use_gzip {
        let compressed = gzip_compress(body.as_bytes());
        let headers = format!(
            "HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n",
            compressed.len()
        );
        [headers.into_bytes(), compressed].concat()
    } else {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        )
        .into_bytes()
    }
}

pub fn binary(body: &[u8]) -> Vec<u8> {
    let headers = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    [headers.into_bytes(), body.to_vec()].concat()
}

pub fn not_found() -> Vec<u8> {
    b"HTTP/1.1 404 Not Found\r\n\r\n".to_vec()
}

pub fn created() -> Vec<u8> {
    b"HTTP/1.1 201 Created\r\n\r\n".to_vec()
}

fn gzip_compress(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

pub fn close_connection() -> Vec<u8> {
    b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec()
}
