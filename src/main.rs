use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8081").unwrap();
    println!("Listening on http://127.0.0.1:8081");

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();

        let mut buf = [0u8; 1024];
        stream.read(&mut buf).unwrap();

        let body = "Hello from Rust!";
        let headers = [
            ("Content-Type", "text/plain"),
            ("Content-Length", &body.len().to_string()),
        ];

        let mut response = String::from("HTTP/1.1 200 OK\r\n");
        for (name, value) in headers {
            response.push_str(&format!("{name}: {value}\r\n"));
        }
        response.push_str("\r\n");
        response.push_str(body);
        stream.write_all(response.as_bytes()).unwrap();
    }
}
