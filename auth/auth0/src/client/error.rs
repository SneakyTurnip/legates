use http::StatusCode;
use thiserror::Error;

/// Errors that can occur while requesting an Auth0 access token.
#[derive(Debug, Error)]
pub enum ClientError<E: std::error::Error + 'static> {
    #[error("HTTP transport failed")]
    Transport(#[source] E),
    #[error("Auth0 returned HTTP {status}: {body}")]
    HttpStatus { status: StatusCode, body: String },
    #[error("could not decode Auth0 token response")]
    Decode(#[from] serde_json::Error),
    #[error("could not build the Auth0 token request")]
    Request(#[from] http::Error),
}
