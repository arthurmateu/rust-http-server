use std::{
    collections::HashMap,
    env,
    io::{BufReader, prelude::*},
    net::TcpStream,
};

pub struct Request {
    pub endpoint: Endpoint,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
}

pub enum Endpoint {
    Root,
    Echo(String),
    UserAgent,
    GetFiles(String),
    PostFiles(String),
    NotFound,
}

pub fn get_request(stream: &TcpStream) -> Request {
    let mut buf_reader = BufReader::new(stream);

    let endpoint = get_line(&mut buf_reader);
    let headers = get_headers(&mut buf_reader);
    let body = get_body(&headers, &mut buf_reader);

    Request {
        endpoint: endpoint,
        headers: headers,
        body: body,
    }
}

fn get_line(buf_reader: &mut BufReader<&TcpStream>) -> Endpoint {
    let line = buf_reader.lines().next().expect("no request line").unwrap();

    if line == "GET / HTTP/1.1" {
        Endpoint::Root
    } else if line.starts_with("GET /echo/") {
        let message = get_request_target("GET /echo/", line);

        Endpoint::Echo(message)
    } else if line.starts_with("GET /user-agent") {
        Endpoint::UserAgent
    } else if line.starts_with("GET /files/") {
        let file_path = get_request_target("GET /files/", line);

        let absolute_file_path =
            format!("{}{}", env::args().collect::<Vec<String>>()[2], file_path);

        Endpoint::GetFiles(absolute_file_path)
    } else if line.starts_with("POST /files/") {
        let file_path = get_request_target("POST /files/", line);

        let absolute_file_path =
            format!("{}{}", env::args().collect::<Vec<String>>()[2], file_path);

        Endpoint::PostFiles(absolute_file_path)
    } else {
        Endpoint::NotFound
    }
}

fn get_headers(buf_reader: &mut BufReader<&TcpStream>) -> HashMap<String, String> {
    let tmp_headers = buf_reader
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

    headers
}

fn get_body(
    headers: &HashMap<String, String>,
    buf_reader: &mut BufReader<&TcpStream>,
) -> Option<String> {
    if headers.contains_key("Content-Length") {
        let len = headers["Content-Length"]
            .parse::<usize>()
            .expect("failed to turn content-length into usize");
        let mut tmp = vec![0u8; len];
        buf_reader.by_ref().read_exact(&mut tmp).unwrap();
        Some(String::from_utf8_lossy(&tmp).into_owned())
    } else {
        None
    }
}

fn get_request_target(prefix: &str, line: String) -> String {
    let target = line
        .strip_prefix(&prefix)
        .expect(&format!("failed to remove prefix on {}", prefix));
    let (target, _) = target.split_at(
        target
            .find(char::is_whitespace)
            .expect("failed to remove postfix on 'GET /echo/'"),
    );

    target.to_string()
}
