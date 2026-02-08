use flate2::Compression;
use flate2::write::GzEncoder;
use std::io::Write;

fn connection_header(keep_alive: bool) -> &'static str {
    if keep_alive {
        ""
    } else {
        "Connection: close\r\n"
    }
}

pub fn ok(body: &str, keep_alive: bool) -> Vec<u8> {
    format!(
        "HTTP/1.1 200 OK\r\n{}\r\n{}",
        connection_header(keep_alive),
        body
    )
    .into_bytes()
}

pub fn text(body: &str, use_gzip: bool, keep_alive: bool) -> Vec<u8> {
    let conn = connection_header(keep_alive);

    if use_gzip {
        let compressed = gzip_compress(body.as_bytes());
        let headers = format!(
            "HTTP/1.1 200 OK\r\n{}Content-Encoding: gzip\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n",
            conn,
            compressed.len()
        );
        [headers.into_bytes(), compressed].concat()
    } else {
        format!(
            "HTTP/1.1 200 OK\r\n{}Content-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            conn,
            body.len(),
            body
        )
        .into_bytes()
    }
}

pub fn binary(body: &[u8], keep_alive: bool) -> Vec<u8> {
    let headers = format!(
        "HTTP/1.1 200 OK\r\n{}Content-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n",
        connection_header(keep_alive),
        body.len()
    );
    [headers.into_bytes(), body.to_vec()].concat()
}

pub fn not_found(keep_alive: bool) -> Vec<u8> {
    format!(
        "HTTP/1.1 404 Not Found\r\n{}\r\n",
        connection_header(keep_alive)
    )
    .into_bytes()
}

pub fn created(keep_alive: bool) -> Vec<u8> {
    format!(
        "HTTP/1.1 201 Created\r\n{}\r\n",
        connection_header(keep_alive)
    )
    .into_bytes()
}

fn gzip_compress(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}
