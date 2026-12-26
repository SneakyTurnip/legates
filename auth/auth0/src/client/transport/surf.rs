//! Surf implementation of the HTTP transport.

use std::future::Future;

use http::{HeaderName, HeaderValue, Request, Response, StatusCode};
use thiserror::Error;

use super::HttpTransport;

/// HTTP transport backed by a reusable Surf client.
#[derive(Clone)]
pub struct SurfTransport {
    client: ::surf::Client,
}

impl Default for SurfTransport {
    fn default() -> Self {
        Self::new(::surf::Client::new())
    }
}

impl SurfTransport {
    /// Creates a transport with the supplied Surf client.
    pub fn new(client: ::surf::Client) -> Self {
        Self { client }
    }
}

impl HttpTransport for SurfTransport {
    type Error = SurfTransportError;

    fn execute(
        &self,
        request: Request<Vec<u8>>,
    ) -> impl Future<Output = Result<Response<Vec<u8>>, Self::Error>> + Send {
        async move {
            let (parts, body) = request.into_parts();
            let method = parts
                .method
                .as_str()
                .parse::<::surf::http::Method>()
                .map_err(|error| SurfTransportError::InvalidRequest(error.to_string()))?;
            let url = parts
                .uri
                .to_string()
                .parse::<::surf::http::Url>()
                .map_err(|error| SurfTransportError::InvalidRequest(error.to_string()))?;
            let mut request = ::surf::Request::new(method, url);
            request.set_body(body);
            for (name, value) in &parts.headers {
                let value = value
                    .to_str()
                    .map_err(|error| SurfTransportError::InvalidRequest(error.to_string()))?;
                request.append_header(name.as_str(), value);
            }

            let mut response = self
                .client
                .send(request)
                .await
                .map_err(SurfTransportError::Client)?;
            let status = StatusCode::from_u16(response.status() as u16)
                .map_err(|error| SurfTransportError::InvalidRequest(error.to_string()))?;
            let mut result = Response::new(Vec::new());
            *result.status_mut() = status;
            for name in response.header_names() {
                let name = HeaderName::from_bytes(name.as_str().as_bytes())
                    .map_err(|error| SurfTransportError::InvalidRequest(error.to_string()))?;
                if let Some(values) = response.header(name.as_str()) {
                    for value in values.iter() {
                        let value = value.as_str().trim();
                        let value = HeaderValue::from_bytes(value.as_bytes()).map_err(|error| {
                            SurfTransportError::InvalidRequest(format!(
                                "invalid value for response header {name}: {error}"
                            ))
                        })?;
                        result.headers_mut().append(name.clone(), value);
                    }
                }
            }
            *result.body_mut() = response
                .body_bytes()
                .await
                .map_err(SurfTransportError::Client)?;
            Ok(result)
        }
    }
}

/// Errors returned by the Surf transport.
#[derive(Debug, Error)]
pub enum SurfTransportError {
    #[error("Surf request failed")]
    Client(::surf::Error),
    #[error("invalid HTTP request or response for Surf: {0}")]
    InvalidRequest(String),
}
