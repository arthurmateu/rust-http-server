#[allow(unused_imports)]
use std::{
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                println!("accepted new connection");

                // We will receive the following response:
                // HTTP/1.1 200 OK\r\n
                // $HEADERS\r\n
                // $RESPONSE_BODY

                stream
                    .write_all("HTTP/1.1 200 OK\r\n\r\n".as_bytes())
                    .expect("Failed to write to buffer");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
