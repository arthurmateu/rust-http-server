#[allow(unused_imports)]
use std::{
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("accepted new connection");
                handle_connection(stream);
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();

    let response = if request_line.as_str() == "GET / HTTP/1.1" {
        "HTTP/1.1 200 OK\r\n\r\n".to_string()
    } else if request_line.as_str().starts_with("GET /echo/") {
        let message = request_line.strip_prefix("GET /echo/").unwrap();
        let (message, _) = message.split_at(message.find(char::is_whitespace).unwrap());

        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            message.len(),
            message
        )
    } else {
        "HTTP/1.1 404 Not Found\r\n\r\n".to_string()
    };

    stream
        .write_all(response.as_bytes())
        .expect("Failed to write to buffer");
}
