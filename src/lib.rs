use std::{
    collections::HashMap,
    env, fs,
    io::{BufReader, prelude::*},
    net::TcpStream,
};

pub struct Request {
    line: String,
    headers: HashMap<String, String>,
    _body: Option<String>,
}

impl Request {
    fn get_endpoint(&self, endpoint: &'static str) -> bool {
        self.line.as_str().starts_with(endpoint)
    }
}

pub fn get_request(stream: &TcpStream) -> Request {
    let mut buf_reader = BufReader::new(stream).lines();

    let line = buf_reader.next().unwrap().unwrap();

    let tmp_headers: Vec<Result<String, std::io::Error>> = buf_reader
        .take_while(|l| !l.as_ref().unwrap().is_empty())
        .collect();

    let mut headers: HashMap<String, String> = HashMap::new();

    for line in tmp_headers {
        let tmp = line.unwrap();
        let kv: Vec<&str> = tmp.split(": ").collect();
        headers.insert(kv[0].to_string(), kv[1].to_string());
    }

    Request {
        line: line,
        headers: headers,
        _body: None,
    }
}

pub fn get_response(request: Request) -> String {
    if request.get_endpoint("GET / HTTP/1.1") {
        return "HTTP/1.1 200 OK\r\n\r\n".to_string();
    }

    if request.get_endpoint("GET /echo/") {
        let tmp_message = request.line.strip_prefix("GET /echo/").unwrap();
        let (message, _) = tmp_message.split_at(tmp_message.find(char::is_whitespace).unwrap());

        return format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            message.len(),
            message
        );
    }

    if request.get_endpoint("GET /user-agent") {
        let message = request.headers.get("User-Agent").unwrap();

        return format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            message.len(),
            message
        );
    }

    if request.get_endpoint("GET /files/") {
        println!("hit");
        let file_path = request.line.strip_prefix("GET /files/").unwrap();
        let (file_path, _) = file_path.split_at(file_path.find(char::is_whitespace).unwrap());

        let absolute_file_path =
            format!("{}{}", env::args().collect::<Vec<String>>()[2], file_path);
        println!("{:?}", absolute_file_path);

        if let Ok(message) = fs::read_to_string(absolute_file_path) {
            println!("{}", message);

            return format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n{}",
                message.len(),
                message
            );
        }
    }

    "HTTP/1.1 404 Not Found\r\n\r\n".to_string()
}
