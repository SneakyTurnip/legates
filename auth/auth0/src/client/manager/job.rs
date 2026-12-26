use std::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
    time::Instant,
};

use super::{
    super::{auth0_client::Auth0Client, error::ClientError, transport::HttpTransport},
    cache::TokenCache,
    config::ManagerConfig,
};

/// Future that refreshes a token until it is dropped or cancelled.
///
/// The caller's supervisor owns and polls this future. Dropping it stops the
/// refresh loop. Its output reports an initial token request failure; failures
/// after the first successful token are retried using the configured interval.
pub struct RefreshJob<E: std::error::Error + 'static> {
    future: Pin<Box<dyn Future<Output = Result<(), ClientError<E>>> + Send + 'static>>,
}

impl<E: std::error::Error + Send + Sync + 'static> RefreshJob<E> {
    pub(super) fn new<T>(client: Auth0Client<T>, cache: TokenCache, config: ManagerConfig) -> Self
    where
        T: HttpTransport<Error = E> + 'static,
    {
        let future = Box::pin(async move {
            cache.refresh_token(&client).await.map_err(|error| {
                tracing::error!(%error, "initial Auth0 token request failed");
                error
            })?;
            tracing::info!("initial Auth0 token cached");

            loop {
                let delay = cache
                    .get_expiry()
                    .map(|expiry| {
                        expiry
                            .saturating_duration_since(Instant::now())
                            .saturating_mul(u32::from(100 - config.refresh_before_expiry_percent))
                            / 100
                    })
                    .unwrap_or(config.retry_interval);
                tracing::debug!(?delay, "scheduled token refresh");
                tokio::time::sleep(delay).await;

                loop {
                    match cache.refresh_token(&client).await {
                        Ok(()) => {
                            tracing::info!("Auth0 token refreshed");
                            break;
                        }
                        Err(error) => {
                            tracing::warn!(
                                %error,
                                retry_in_secs = config.retry_interval.as_secs_f64(),
                                "token refresh failed; retaining the current token if still valid"
                            );
                            tokio::time::sleep(config.retry_interval).await;
                        }
                    }
                }
            }
        });
        Self { future }
    }
}

impl<E: std::error::Error + 'static> Future for RefreshJob<E> {
    type Output = Result<(), ClientError<E>>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.get_mut().future.as_mut().poll(cx)
    }
}
