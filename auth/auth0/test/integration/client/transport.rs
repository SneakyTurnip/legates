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

fn start_token_server(responses: Vec<(u16, Vec<u8>)>) -> (Url, thread::JoinHandle<Vec<Vec<u8>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let endpoint = Url::parse(&format!("http://{address}/oauth/token")).unwrap();

    let server = thread::spawn(move || {
        responses
            .into_iter()
            .map(|(status, response_body)| {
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

                let reason = match status {
                    200 => "OK",
                    400 => "Bad Request",
                    503 => "Service Unavailable",
                    _ => "Test Response",
                };
                let response_headers = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    response_body.len()
                );
                let stream = reader.get_mut();
                stream.write_all(response_headers.as_bytes()).unwrap();
                stream.write_all(&response_body).unwrap();
                stream.flush().unwrap();

                captured_request
            })
            .collect()
    });

    (endpoint, server)
}

async fn client_round_trip<T>(transport: T)
where
    T: HttpTransport,
{
    let token_response =
        br#"{"access_token":"local-test-token","token_type":"Bearer","expires_in":3600}"#;
    let (endpoint, server) = start_token_server(vec![(200, token_response.to_vec())]);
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

    let token = client.send().await.unwrap();
    assert_eq!(token.value().expose_secret(), "local-test-token");
    assert_eq!(token.token_type(), "Bearer");
    assert_eq!(token.expires_in(), 3600);

    let captured_request = server.join().unwrap().pop().unwrap();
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

#[cfg(all(feature = "retry", feature = "reqwest"))]
#[tokio::test]
async fn retries_with_each_backoff_policy() {
    let token_response =
        br#"{"access_token":"retried-token","token_type":"Bearer","expires_in":3600}"#;
    let responses = (0..3)
        .flat_map(|_| {
            [
                (503, b"temporary outage".to_vec()),
                (200, token_response.to_vec()),
            ]
        })
        .collect();
    let (endpoint, server) = start_token_server(responses);
    use legates_auth0::client::retry::policy::{
        ConstantBuilder, ExponentialBuilder, FibonacciBuilder, RetryPolicy,
    };

    let policies = [
        RetryPolicy::Constant(
            ConstantBuilder::default()
                .with_delay(Duration::ZERO)
                .with_max_times(1),
        ),
        RetryPolicy::Exponential(
            ExponentialBuilder::default()
                .with_min_delay(Duration::ZERO)
                .with_max_delay(Duration::ZERO)
                .with_max_times(1),
        ),
        RetryPolicy::Fibonacci(
            FibonacciBuilder::default()
                .with_min_delay(Duration::ZERO)
                .with_max_delay(Duration::ZERO)
                .with_max_times(1),
        ),
    ];

    for policy in policies {
        let client = Auth0Client::new_with_transport(
            Config::new_with_formatter(
                "tenant.eu.auth0.com",
                "integration-client",
                "integration-secret",
                "https://tenant.eu.auth0.com/api/v2/",
                |_| Ok(endpoint.clone()),
            )
            .unwrap(),
            legates_auth0::client::transport::ReqwestTransport::default(),
        )
        .add_retry_policy(policy);

        let token = client.send().await.unwrap();
        assert_eq!(token.value().expose_secret(), "retried-token");
    }

    assert_eq!(server.join().unwrap().len(), 6);
}

#[cfg(all(feature = "retry", feature = "reqwest"))]
#[tokio::test]
async fn does_not_retry_client_errors() {
    let (endpoint, server) = start_token_server(vec![(400, b"invalid request".to_vec())]);
    let client = Auth0Client::new_with_transport(
        Config::new_with_formatter(
            "tenant.eu.auth0.com",
            "integration-client",
            "integration-secret",
            "https://tenant.eu.auth0.com/api/v2/",
            |_| Ok(endpoint.clone()),
        )
        .unwrap(),
        legates_auth0::client::transport::ReqwestTransport::default(),
    );
    let backoff = legates_auth0::client::retry::policy::ExponentialBuilder::default()
        .with_min_delay(Duration::ZERO)
        .with_max_delay(Duration::ZERO)
        .with_max_times(1);

    assert!(client.add_retry_policy(backoff).send().await.is_err());
    assert_eq!(server.join().unwrap().len(), 1);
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
