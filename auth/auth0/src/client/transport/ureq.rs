//! Ureq implementation of the HTTP transport.

use http::{Request, Response};
use std::future::Future;
use thiserror::Error;

use super::HttpTransport;

/// HTTP transport backed by Ureq on Tokio's blocking worker pool.
///
/// Calling `HttpTransport::execute` requires an active Tokio runtime when the
/// `ureq` feature is enabled.
#[derive(Clone)]
pub struct UreqTransport {
    agent: ::ureq::Agent,
}

impl Default for UreqTransport {
    fn default() -> Self {
        let config = ::ureq::config::Config::builder()
            .http_status_as_error(false)
            .build();
        Self {
            agent: ::ureq::Agent::new_with_config(config),
        }
    }
}

impl UreqTransport {
    /// Creates a transport with the supplied Ureq agent.
    pub fn new(agent: ::ureq::Agent) -> Self {
        Self { agent }
    }
}

impl HttpTransport for UreqTransport {
    type Error = UreqTransportError;

    fn execute(
        &self,
        request: Request<Vec<u8>>,
    ) -> impl Future<Output = Result<Response<Vec<u8>>, Self::Error>> + Send {
        let agent = self.agent.clone();
        async move {
            ::tokio::task::spawn_blocking(move || {
                let mut response = agent.run(request).map_err(UreqTransportError::Client)?;
                let status = response.status();
                let headers = response.headers().clone();
                let body = response
                    .body_mut()
                    .read_to_vec()
                    .map_err(UreqTransportError::Client)?;
                let mut result = Response::new(body);
                *result.status_mut() = status;
                *result.headers_mut() = headers;
                Ok(result)
            })
            .await
            .map_err(UreqTransportError::Join)?
        }
    }
}

/// Errors returned by the Ureq transport.
#[derive(Debug, Error)]
pub enum UreqTransportError {
    #[error("Ureq request failed")]
    Client(#[source] ::ureq::Error),
    #[error("Ureq blocking worker failed")]
    Join(#[source] ::tokio::task::JoinError),
}
