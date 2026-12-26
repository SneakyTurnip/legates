//! Auth0 client configuration and request entry points.

#[cfg(feature = "retry")]
use super::retry::policy::{RetryPolicy, is_retryable};
#[cfg(any(feature = "reqwest", feature = "hyper", feature = "surf"))]
use super::transport::DefaultTransport;
use super::{config::Config, error::ClientError, request::AccessToken, transport::HttpTransport};
#[cfg(feature = "retry")]
use backon::{BackoffBuilder, FuturesTimerSleeper, Retryable};

/// Auth0 client that uses an injected HTTP transport.
#[derive(Debug)]
pub struct Auth0Client<T> {
    pub(super) config: Config,
    pub(super) transport: T,
    #[cfg(feature = "retry")]
    retry_policy: Option<RetryPolicy>,
}

impl<T> Auth0Client<T>
where
    T: HttpTransport,
{
    /// Creates a client from config and an injected reusable transport.
    pub fn new_with_transport(config: Config, transport: T) -> Self {
        Self {
            config,
            transport,
            #[cfg(feature = "retry")]
            retry_policy: None,
        }
    }

    /// Sets the retry policy used for token requests made by this client.
    #[cfg(feature = "retry")]
    pub fn add_retry_policy(mut self, policy: impl Into<RetryPolicy>) -> Self {
        self.retry_policy = Some(policy.into());
        self
    }

    /// Requests an access token using the configured client credentials.
    ///
    /// This borrows the client, so it can be used to request tokens repeatedly.
    pub async fn send(&self) -> Result<AccessToken, ClientError<T::Error>> {
        #[cfg(feature = "retry")]
        if let Some(policy) = self.retry_policy {
            return match policy {
                RetryPolicy::Constant(backoff) => send_with_backoff(self, backoff).await,
                RetryPolicy::Exponential(backoff) => send_with_backoff(self, backoff).await,
                RetryPolicy::Fibonacci(backoff) => send_with_backoff(self, backoff).await,
            };
        }

        super::request::token::send_token(self).await
    }

    /// Returns the config used by this client.
    pub fn config(&self) -> &Config {
        &self.config
    }
}

#[cfg(feature = "retry")]
async fn send_with_backoff<T, B>(
    client: &Auth0Client<T>,
    backoff: B,
) -> Result<AccessToken, ClientError<T::Error>>
where
    T: HttpTransport,
    B: BackoffBuilder,
{
    (|| async { super::request::token::send_token(client).await })
        .retry(backoff)
        .sleep(FuturesTimerSleeper)
        .when(is_retryable)
        .await
}

#[cfg(any(feature = "reqwest", feature = "hyper", feature = "surf"))]
impl Auth0Client<DefaultTransport> {
    /// Creates a client with the default transport selected by crate features.
    pub fn new(config: Config) -> Self {
        Self::new_with_transport(config, DefaultTransport::default())
    }
}
