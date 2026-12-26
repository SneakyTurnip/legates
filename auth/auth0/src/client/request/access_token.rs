//! Access token returned by Auth0.

use secrecy::SecretString;

/// Access token returned by Auth0.
#[derive(Clone, Debug)]
pub struct AccessToken {
    value: SecretString,
    token_type: String,
    expires_in: u64,
}

impl AccessToken {
    pub(in crate::client) fn new(value: String, token_type: String, expires_in: u64) -> Self {
        Self {
            value: value.into(),
            token_type,
            expires_in,
        }
    }

    /// The secret bearer token value.
    pub fn value(&self) -> &SecretString {
        &self.value
    }

    /// Token type reported by Auth0, usually `Bearer`.
    pub fn token_type(&self) -> &str {
        &self.token_type
    }

    /// Token lifetime in seconds.
    pub fn expires_in(&self) -> u64 {
        self.expires_in
    }
}

#[cfg(test)]
#[path = "../../../test/unit/client/request/access_token.rs"]
mod tests;
