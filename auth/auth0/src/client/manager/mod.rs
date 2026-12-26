//! Shared access-token cache and executor-owned refresh job.

mod cache;
mod config;
mod error;
mod handle;
mod job;

use super::{auth0_client::Auth0Client, transport::HttpTransport};
pub use config::ManagerConfig;
pub use error::ManagerConfigError;
pub use handle::TokenHandle;
pub use job::RefreshJob;

/// Builds a shared token cache and its refresh job from an Auth0 client.
pub struct TokenManager<T> {
    client: Auth0Client<T>,
    config: ManagerConfig,
}

impl<T> TokenManager<T>
where
    T: HttpTransport + 'static,
    T::Error: 'static,
{
    /// Creates a manager with the default refresh settings.
    pub fn new(client: Auth0Client<T>) -> Self {
        Self {
            client,
            config: ManagerConfig::default(),
        }
    }

    /// Creates a manager with explicit refresh settings.
    pub fn new_with_config(client: Auth0Client<T>, config: ManagerConfig) -> Self {
        Self { client, config }
    }

    /// Creates a read-only token handle and a future that keeps its token refreshed.
    ///
    /// The future does not start until it is polled by the caller's executor.
    /// `handle.get_token()` may therefore return `None` until its first request succeeds.
    pub fn run_with_refresh(
        self,
    ) -> Result<(TokenHandle, RefreshJob<T::Error>), ManagerConfigError> {
        self.config.validate()?;
        let cache = cache::TokenCache::default();
        let handle = cache.handle();
        let job = RefreshJob::new(self.client, cache.clone(), self.config);
        Ok((handle, job))
    }
}
