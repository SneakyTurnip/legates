//! HTTP transport interface used by the Auth0 client.

use std::error::Error;
use std::future::Future;

use http::{Request, Response};

#[cfg(feature = "hyper")]
mod hyper;
#[cfg(feature = "reqwest")]
mod reqwest;
#[cfg(feature = "surf")]
mod surf;
#[cfg(feature = "ureq")]
mod ureq;

#[cfg(feature = "hyper")]
pub use hyper::{HyperTransport, HyperTransportError};
#[cfg(feature = "reqwest")]
pub use reqwest::ReqwestTransport;
#[cfg(feature = "surf")]
pub use surf::{SurfTransport, SurfTransportError};
#[cfg(feature = "ureq")]
pub use ureq::{UreqTransport, UreqTransportError};

/// Executes buffered HTTP requests without choosing a specific HTTP library.
///
/// Consumers can implement this trait for their preferred HTTP client. The
/// optional `reqwest` feature provides one implementation.
pub trait HttpTransport: Send + Sync {
    /// Error returned by this transport implementation.
    type Error: Error + Send + Sync + 'static;

    /// Sends a request and returns its response, including non-success status
    /// codes. The caller decides how to interpret the status and body.
    fn execute(
        &self,
        request: Request<Vec<u8>>,
    ) -> impl Future<Output = Result<Response<Vec<u8>>, Self::Error>> + Send;
}
