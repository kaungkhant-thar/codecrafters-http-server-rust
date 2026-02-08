pub fn ok(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\n\r\n{}", body)
}

pub fn text(body: &str, content_encoding: &str) -> String {
    println!("content_encoding: {}", content_encoding);
    let encoding_header = if content_encoding == "gzip" {
        format!("Content-Encoding: {}\r\n", content_encoding)
    } else {
        String::new()
    };

    format!(
        "HTTP/1.1 200 OK\r\n{}Content-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
        encoding_header,
        body.len(),
        body
    )
}

pub fn binary(body: &[u8]) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        String::from_utf8_lossy(body)
    )
}

pub fn not_found() -> String {
    "HTTP/1.1 404 Not Found\r\n\r\n".to_string()
}

pub fn created() -> String {
    "HTTP/1.1 201 Created\r\n\r\n".to_string()
}
