use std::{
    collections::HashMap,
    env, fs,
    io::{BufReader, prelude::*},
    net::TcpStream,
};

pub struct Request {
    line: String,
    headers: HashMap<String, String>,
    body: Option<String>,
}

impl Request {
    fn get_endpoint(&self, endpoint: &'static str) -> bool {
        self.line.as_str().starts_with(endpoint)
    }
}

pub fn get_request(stream: &TcpStream) -> Request {
    let mut buf_reader = BufReader::new(stream);

    let line = buf_reader.by_ref().lines().next().unwrap().unwrap();

    let tmp_headers = buf_reader
        .by_ref()
        .lines()
        .by_ref()
        .take_while(|l| !l.as_ref().unwrap().is_empty())
        .collect::<Vec<Result<String, std::io::Error>>>();

    let mut headers: HashMap<String, String> = HashMap::new();

    for line in tmp_headers {
        let tmp = line.unwrap();
        let kv: Vec<&str> = tmp.split(": ").collect();
        headers.insert(kv[0].to_string(), kv[1].to_string());
    }

    let body = if headers.contains_key("Content-Length") {
        let len = headers["Content-Length"]
            .parse::<usize>()
            .expect("failed to turn content-length into usize");
        let mut tmp = vec![0u8; len];
        buf_reader.by_ref().read_exact(&mut tmp).unwrap();
        Some(String::from_utf8_lossy(&tmp).into_owned())
    } else {
        None
    };

    Request {
        line: line,
        headers: headers,
        body: body,
    }
}

pub fn get_response(request: Request) -> String {
    if request.get_endpoint("GET / HTTP/1.1") {
        return "HTTP/1.1 200 OK\r\n\r\n".to_string();
    }

    if request.get_endpoint("GET /echo/") {
        let tmp_message = request
            .line
            .strip_prefix("GET /echo/")
            .expect("failed to remove prefix on 'GET /echo/'");
        let (message, _) = tmp_message.split_at(
            tmp_message
                .find(char::is_whitespace)
                .expect("failed to remove postfix on 'GET /echo/'"),
        );

        return format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            message.len(),
            message
        );
    }

    if request.get_endpoint("GET /user-agent") {
        let message = request
            .headers
            .get("User-Agent")
            .expect("failed to find 'User-Agent' on headers");

        return format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            message.len(),
            message
        );
    }

    if request.get_endpoint("GET /files/") {
        let file_path = request
            .line
            .strip_prefix("GET /files/")
            .expect("failed to remove prefix on 'GET /files/'");
        let (file_path, _) = file_path.split_at(
            file_path
                .find(char::is_whitespace)
                .expect("failed to remove prefix on 'GET /files/'"),
        );

        let absolute_file_path =
            format!("{}{}", env::args().collect::<Vec<String>>()[2], file_path);

        if let Ok(message) = fs::read_to_string(absolute_file_path) {
            return format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\r\n{}",
                message.len(),
                message
            );
        }
    }

    if request.get_endpoint("POST /files/") {
        let file_path = request
            .line
            .strip_prefix("POST /files/")
            .expect("failed to remove prefix on 'POST /files/'");
        let (file_path, _) = file_path.split_at(
            file_path
                .find(char::is_whitespace)
                .expect("failed to remove prefix on 'POST /files/'"),
        );

        let absolute_file_path =
            format!("{}{}", env::args().collect::<Vec<String>>()[2], file_path);

        if let Some(contents) = request.body {
            if let Ok(_) = fs::write(absolute_file_path, contents) {
                return "HTTP/1.1 201 Created\r\n\r\n".to_string();
            }
        }
    }

    "HTTP/1.1 404 Not Found\r\n\r\n".to_string()
}
