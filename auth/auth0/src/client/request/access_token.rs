//! Access token returned by Auth0.

use secrecy::SecretString;

/// Access token returned by Auth0.
#[derive(Clone, Debug)]
pub struct AccessToken {
    value: SecretString,
    token_type: String,
    expires_in: u64,
    scope: Option<String>,
}

impl AccessToken {
    pub(in crate::client) fn new(
        value: String,
        token_type: String,
        expires_in: u64,
        scope: Option<String>,
    ) -> Self {
        Self {
            value: SecretString::new(value),
            token_type,
            expires_in,
            scope,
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

    /// Scope string reported by Auth0, if present.
    pub fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }
}
