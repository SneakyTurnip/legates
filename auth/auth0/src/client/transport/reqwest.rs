//! `reqwest` implementation of the transport interface.

use std::future::Future;

use http::{Request, Response};

use super::HttpTransport;

/// HTTP transport backed by a reusable `reqwest::Client`.
#[derive(Clone, Debug)]
pub struct ReqwestTransport {
    client: ::reqwest::Client,
}

impl Default for ReqwestTransport {
    fn default() -> Self {
        Self::new(::reqwest::Client::new())
    }
}

impl ReqwestTransport {
    /// Creates transport with the supplied client configuration.
    pub fn new(client: ::reqwest::Client) -> Self {
        Self { client }
    }

    /// Returns the underlying client for further configuration or inspection.
    pub fn client(&self) -> &::reqwest::Client {
        &self.client
    }
}

impl HttpTransport for ReqwestTransport {
    type Error = ::reqwest::Error;

    fn execute(
        &self,
        request: Request<Vec<u8>>,
    ) -> impl Future<Output = Result<Response<Vec<u8>>, Self::Error>> + Send {
        async move {
            let (parts, body) = request.into_parts();
            let response = self
                .client
                .request(parts.method, parts.uri.to_string())
                .headers(parts.headers)
                .body(body)
                .send()
                .await?;

            let status = response.status();
            let version = response.version();
            let headers = response.headers().clone();
            let body = response.bytes().await?.to_vec();

            let mut result = Response::new(body);
            *result.status_mut() = status;
            *result.version_mut() = version;
            *result.headers_mut() = headers;
            Ok(result)
        }
    }
}
