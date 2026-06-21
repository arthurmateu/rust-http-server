mod request;
mod response;

use crate::{request::get_request, response::get_response};
use std::{
    io::prelude::*,
    net::{TcpListener, TcpStream},
    thread,
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("accepted new connection");
                thread::spawn(|| {
                    handle_connection(stream);
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut keep_alive = true;

    while keep_alive {
        let request = get_request(&stream);
        let response = get_response(request);
        keep_alive = response.connection_status;

        stream
            .write_all(&response.body)
            .expect("Failed to write to buffer");
    }
}
