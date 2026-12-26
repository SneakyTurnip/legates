//! Hyper implementation of the HTTP transport.

use std::future::Future;
use std::sync::Arc;

use bytes::Bytes;
use http::{Request, Response};
use http_body_util::{BodyExt, Full};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::{
    client::legacy::{Client, Error as ClientError},
    rt::TokioExecutor,
};
use thiserror::Error;

use super::HttpTransport;

type HyperClient =
    Client<HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>, Full<Bytes>>;

/// HTTP transport backed by Hyper with a Rustls HTTPS connector.
#[derive(Clone)]
pub struct HyperTransport {
    client: HyperClient,
}

impl Default for HyperTransport {
    fn default() -> Self {
        Self::new().expect("the built-in Rustls provider and web roots are valid")
    }
}

impl HyperTransport {
    /// Creates a transport using Rustls and Mozilla's WebPKI root certificates.
    pub fn new() -> Result<Self, rustls::Error> {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let connector = HttpsConnectorBuilder::new()
            .with_provider_and_webpki_roots(provider)?
            .https_or_http()
            .enable_http1()
            .enable_http2()
            .build();
        let client = Client::builder(TokioExecutor::new()).build(connector);
        Ok(Self { client })
    }
}

impl HttpTransport for HyperTransport {
    type Error = HyperTransportError;

    fn execute(
        &self,
        request: Request<Vec<u8>>,
    ) -> impl Future<Output = Result<Response<Vec<u8>>, Self::Error>> + Send {
        let client = self.client.clone();
        async move {
            let (parts, body) = request.into_parts();
            let request = Request::from_parts(parts, Full::new(Bytes::from(body)));
            let response = client
                .request(request)
                .await
                .map_err(HyperTransportError::Client)?;
            let (parts, body) = response.into_parts();
            let body = body
                .collect()
                .await
                .map_err(HyperTransportError::Body)?
                .to_bytes()
                .to_vec();
            Ok(Response::from_parts(parts, body))
        }
    }
}

/// Errors returned by the Hyper transport.
#[derive(Debug, Error)]
pub enum HyperTransportError {
    #[error("Hyper request failed")]
    Client(#[source] ClientError),
    #[error("could not read Hyper response body")]
    Body(#[source] hyper::Error),
}
