#![cfg(any(feature = "reqwest", feature = "hyper", feature = "surf"))]

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    thread,
    time::Duration,
};

use legates_auth0::client::{Auth0Client, config::Config, transport::HttpTransport};
use secrecy::ExposeSecret;
use url::{Url, form_urlencoded};

fn start_token_server() -> (Url, thread::JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let endpoint = Url::parse(&format!("http://{address}/oauth/token")).unwrap();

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

        let response_body =
            br#"{"access_token":"local-test-token","token_type":"Bearer","expires_in":3600}"#;
        let response_headers = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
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

async fn client_round_trip<T>(transport: T)
where
    T: HttpTransport,
{
    let (endpoint, server) = start_token_server();
    let client = Auth0Client::new_with_transport(
        Config::new_with_formatter(
            "tenant.eu.auth0.com",
            "integration-client",
            "integration-secret",
            "https://tenant.eu.auth0.com/api/v2/",
            |_| Ok(endpoint.clone()),
        )
        .unwrap(),
        transport,
    );

    let token = client.client_credentials().send().await.unwrap();
    assert_eq!(token.value().expose_secret(), "local-test-token");
    assert_eq!(token.token_type(), "Bearer");
    assert_eq!(token.expires_in(), 3600);

    let captured_request = server.join().unwrap();
    let request_text = String::from_utf8(captured_request).unwrap();
    assert!(request_text.starts_with("POST /oauth/token HTTP/1.1\r\n"));
    assert!(
        request_text
            .to_ascii_lowercase()
            .contains("content-type: application/x-www-form-urlencoded")
    );

    let (_, form) = request_text.split_once("\r\n\r\n").unwrap();
    let fields = form_urlencoded::parse(form.as_bytes())
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect::<std::collections::HashMap<_, _>>();
    assert_eq!(fields["grant_type"], "client_credentials");
    assert_eq!(fields["client_id"], "integration-client");
    assert_eq!(fields["client_secret"], "integration-secret");
    assert_eq!(fields["audience"], "https://tenant.eu.auth0.com/api/v2/");
    assert!(!fields.contains_key("scope"));
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn auth0_client_round_trip_with_reqwest() {
    client_round_trip(legates_auth0::client::transport::ReqwestTransport::default()).await;
}

#[cfg(feature = "hyper")]
#[tokio::test]
async fn auth0_client_round_trip_with_hyper() {
    client_round_trip(legates_auth0::client::transport::HyperTransport::default()).await;
}

#[cfg(feature = "surf")]
#[tokio::test]
async fn auth0_client_round_trip_with_surf() {
    client_round_trip(legates_auth0::client::transport::SurfTransport::default()).await;
}
