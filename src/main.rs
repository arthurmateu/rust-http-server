use codecrafters_http_server::{get_request, get_response};
use std::{
    io::prelude::*,
    net::{TcpListener, TcpStream},
    thread,
};

// Take one argument (called --directory) which directs to a file
// on the get_response, if it exists, just print that file
// otherwise, 404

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
    let request = get_request(&stream);
    let response = get_response(request);

    stream
        .write_all(response.as_bytes())
        .expect("Failed to write to buffer");
}
