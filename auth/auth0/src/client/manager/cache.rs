use std::{
    sync::{Arc, RwLock},
    time::{Duration, Instant},
};

use super::super::{auth0_client::Auth0Client, error::ClientError, transport::HttpTransport};
use super::handle::{CachedToken, TokenHandle};

/// Internal token state managed by the refresh job.
#[derive(Clone, Default)]
pub(super) struct TokenCache {
    current: Arc<RwLock<Option<CachedToken>>>,
}

impl TokenCache {
    pub(super) fn handle(&self) -> TokenHandle {
        TokenHandle {
            current: Arc::clone(&self.current),
        }
    }

    pub(super) async fn refresh_token<T>(
        &self,
        client: &Auth0Client<T>,
    ) -> Result<(), ClientError<T::Error>>
    where
        T: HttpTransport,
    {
        let token = client.send().await?;
        let expires_at = Instant::now() + Duration::from_secs(token.expires_in());
        *self
            .current
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) =
            Some(CachedToken { token, expires_at });
        Ok(())
    }

    pub(super) fn get_expiry(&self) -> Option<Instant> {
        self.current
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            .map(|cached| cached.expires_at)
    }
}
