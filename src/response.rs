use crate::request::{Endpoint, Request};
use flate2::{Compression, write::GzEncoder};
use std::{collections::HashMap, fs, io::Write};

pub struct Response {
    pub body: Vec<u8>,
    pub connection_status: bool,
}

pub fn get_response(request: Request) -> Response {
    match request.endpoint {
        Endpoint::Root => get_response_body("200 OK", &request.headers, None, None),
        Endpoint::Echo(message) => get_response_body(
            "200 OK",
            &request.headers,
            Some(message),
            Some("text/plain"),
        ),
        Endpoint::UserAgent => {
            let message = request
                .headers
                .get("User-Agent")
                .expect("failed to find 'User-Agent' on headers")
                .to_string();

            get_response_body(
                "200 OK",
                &request.headers,
                Some(message),
                Some("text/plain"),
            )
        }
        Endpoint::GetFiles(absolute_file_path) => {
            if let Ok(message) = fs::read_to_string(absolute_file_path) {
                get_response_body(
                    "200 OK",
                    &request.headers,
                    Some(message),
                    Some("application/octet-stream"),
                )
            } else {
                get_response_body("404 Not Found", &request.headers, None, None)
            }
        }
        Endpoint::PostFiles(absolute_file_path) => {
            if let Some(contents) = request.body {
                if let Ok(_) = fs::write(absolute_file_path, contents) {
                    return get_response_body("201 Created", &request.headers, None, None);
                }
            }
            get_response_body("404 Not Found", &request.headers, None, None)
        }
        Endpoint::NotFound => get_response_body("404 Not Found", &request.headers, None, None),
    }
}

fn get_response_body(
    status: &str,
    headers: &HashMap<String, String>,
    body: Option<String>,
    content_type: Option<&str>,
) -> Response {
    let mut response_body = Vec::new();
    let mut connection_status = true;

    let response_line = format!("HTTP/1.1 {}\r\n", status);

    response_body.extend_from_slice(response_line.as_bytes());

    if let Some(body) = body {
        let mut body = body.as_bytes().to_vec();

        if headers.contains_key("Accept-Encoding") {
            for encoding in headers["Accept-Encoding"].split(", ") {
                if encoding == "gzip" {
                    let content_encoding_header = "Content-Encoding: gzip\r\n";
                    response_body.extend_from_slice(content_encoding_header.as_bytes());

                    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
                    encoder.write_all(&body).unwrap();
                    body = encoder.finish().unwrap();

                    break;
                }
            }
        }

        let content_type_header =
            format!("Content-Type: {}\r\n", content_type.unwrap_or("text/plain"));
        response_body.extend_from_slice(content_type_header.as_bytes());

        let content_length_header: String = format!("Content-Length: {}\r\n", body.len());
        response_body.extend_from_slice(content_length_header.as_bytes());

        if headers.contains_key("Connection") && headers["Connection"] == "close" {
            let connection_closure_header = "Connection: close\r\n";
            response_body.extend_from_slice(connection_closure_header.as_bytes());
            connection_status = false;
        }

        response_body.extend_from_slice("\r\n".as_bytes());
        response_body.extend_from_slice(&body);
    } else {
        response_body.extend_from_slice("\r\n".as_bytes());
    }

    Response {
        body: response_body,
        connection_status: connection_status,
    }
}
