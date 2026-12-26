use std::{
    sync::{Arc, RwLock},
    time::Instant,
};

use super::super::request::AccessToken;

pub(super) struct CachedToken {
    pub(super) token: AccessToken,
    pub(super) expires_at: Instant,
}

/// Read-only, cloneable access to the token managed by a refresh job.
#[derive(Clone)]
pub struct TokenHandle {
    pub(super) current: Arc<RwLock<Option<CachedToken>>>,
}

impl TokenHandle {
    /// Returns the cached token if it has not expired.
    pub fn get_token(&self) -> Option<AccessToken> {
        let current = self
            .current
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        current
            .as_ref()
            .filter(|cached| Instant::now() < cached.expires_at)
            .map(|cached| cached.token.clone())
    }

    /// Returns the cached token's expiration time, if a token has been loaded.
    pub fn get_expiry(&self) -> Option<Instant> {
        self.current
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            .map(|cached| cached.expires_at)
    }
}
