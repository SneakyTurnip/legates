//! HTTP client code for the Auth0 API.

mod auth0_client;
pub mod config;
mod error;
#[cfg(feature = "token-manager")]
pub mod manager;
pub mod request;
#[cfg(feature = "retry")]
pub mod retry;
pub mod transport;

pub use auth0_client::Auth0Client;
pub use error::ClientError;
pub use request::AccessToken;
