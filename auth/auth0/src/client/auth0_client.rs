//! Auth0 client configuration and request entry points.

use super::{config::Config, request::TokenRequestBuilder, transport::HttpTransport};

/// Auth0 client that uses an injected HTTP transport.
#[derive(Debug)]
pub struct Auth0Client<T> {
    pub(super) config: Config,
    pub(super) transport: T,
}

impl<T> Auth0Client<T>
where
    T: HttpTransport,
{
    /// Creates a client from config and a reusable transport instance.
    pub fn new(config: Config, transport: T) -> Self {
        Self { config, transport }
    }

    /// Starts a client-credentials token request.
    pub fn client_credentials(&self) -> TokenRequestBuilder<'_, T> {
        TokenRequestBuilder::new(self)
    }

    /// Returns the config used by this client.
    pub fn config(&self) -> &Config {
        &self.config
    }
}
