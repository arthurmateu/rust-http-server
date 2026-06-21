use crate::request::{Endpoint, Request};
use std::{collections::HashMap, fs};

pub fn get_response(request: Request) -> String {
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
        Endpoint::Failed => get_response_body("404 Not Found", &request.headers, None, None),
    }
}

fn get_response_body(
    status: &str,
    headers: &HashMap<String, String>,
    body: Option<String>,
    content_type: Option<&str>,
) -> String {
    let mut response_body: Vec<String> = Vec::new();
    let response_line = format!("HTTP/1.1 {}", status);

    response_body.push(response_line);

    if let Some(body) = body {
        if headers.contains_key("Accept-Encoding") {
            for encoding in headers["Accept-Encoding"].split(", ") {
                if encoding == "gzip" {
                    let content_encoding_header = String::from("Content-Encoding: gzip");
                    response_body.push(content_encoding_header);
                    break;
                }
            }
        }

        let content_type_header = format!("Content-Type: {}", content_type.unwrap_or("text/plain"));

        let content_length_header: String = format!("Content-Length: {}\r\n", body.len());

        response_body.extend_from_slice(&[content_type_header, content_length_header, body]);
    } else {
        response_body.push(String::from("\r\n\r\n"));
    }
    response_body.join("\r\n")
}
