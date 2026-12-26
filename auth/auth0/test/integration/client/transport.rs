#![cfg(any(feature = "reqwest", feature = "hyper", feature = "surf"))]

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    thread,
    time::Duration,
};

use http::{Request, StatusCode, header};
use legates_auth0::client::transport::HttpTransport;
use url::Url;

fn start_server() -> (Url, thread::JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let endpoint = Url::parse(&format!("http://{address}/adapter-test")).unwrap();

    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut reader = BufReader::new(stream);
        let mut captured_request = Vec::new();
        let mut content_length = 0;

        loop {
            let mut line = Vec::new();
            reader.read_until(b'\n', &mut line).unwrap();
            if line == b"\r\n" {
                captured_request.extend_from_slice(&line);
                break;
            }

            if let Ok(header) = std::str::from_utf8(&line)
                && let Some((name, value)) = header.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                content_length = value.trim().parse().unwrap();
            }

            captured_request.extend_from_slice(&line);
        }

        let mut body = vec![0; content_length];
        reader.read_exact(&mut body).unwrap();
        captured_request.extend_from_slice(&body);

        let response_body = b"local-test-response";
        let response_headers = format!(
            "HTTP/1.1 201 Created\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            response_body.len()
        );
        let stream = reader.get_mut();
        stream.write_all(response_headers.as_bytes()).unwrap();
        stream.write_all(response_body).unwrap();
        stream.flush().unwrap();

        captured_request
    });

    (endpoint, server)
}

async fn transport_round_trip<T>(transport: T)
where
    T: HttpTransport,
{
    let (endpoint, server) = start_server();
    let request = Request::post(endpoint.as_str())
        .header(header::CONTENT_TYPE, "text/plain")
        .body(b"adapter-test-request".to_vec())
        .unwrap();
    let response = transport.execute(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(response.body(), b"local-test-response");

    let captured_request = server.join().unwrap();
    let request_text = String::from_utf8(captured_request).unwrap();
    assert!(request_text.starts_with("POST /adapter-test HTTP/1.1\r\n"));
    assert!(
        request_text
            .to_ascii_lowercase()
            .contains("content-type: text/plain")
    );
    assert!(request_text.ends_with("\r\n\r\nadapter-test-request"));
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn reqwest_transport_sends_and_receives_over_http() {
    transport_round_trip(legates_auth0::client::transport::ReqwestTransport::default()).await;
}

#[cfg(feature = "hyper")]
#[tokio::test]
async fn hyper_transport_sends_and_receives_over_http() {
    transport_round_trip(legates_auth0::client::transport::HyperTransport::default()).await;
}

#[cfg(feature = "surf")]
#[tokio::test]
async fn surf_transport_sends_and_receives_over_http() {
    transport_round_trip(legates_auth0::client::transport::SurfTransport::default()).await;
}
