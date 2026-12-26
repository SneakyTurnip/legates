//! Client-credentials token request builder.

#[cfg(feature = "retry")]
use backon::{BackoffBuilder, FuturesTimerSleeper, Retryable};
use http::{Request, header};
use secrecy::ExposeSecret;
use serde::Deserialize;
use url::form_urlencoded;

use super::super::{auth0_client::Auth0Client, error::ClientError, transport::HttpTransport};
use super::access_token::AccessToken;
#[cfg(feature = "retry")]
use crate::client::retry::policy::{RetryPolicy, is_retryable};

/// Builder for an Auth0 client-credentials token request.
#[derive(Debug)]
pub struct TokenRequestBuilder<'client, T> {
    client: &'client Auth0Client<T>,
    #[cfg(feature = "retry")]
    retry_policy: Option<RetryPolicy>,
}

impl<'client, T> TokenRequestBuilder<'client, T>
where
    T: HttpTransport,
{
    pub(in crate::client) fn new(client: &'client Auth0Client<T>) -> Self {
        Self {
            client,
            #[cfg(feature = "retry")]
            retry_policy: None,
        }
    }

    /// Sends the request and returns the access token.
    pub async fn send(self) -> Result<AccessToken, ClientError<T::Error>> {
        #[cfg(feature = "retry")]
        if let Some(policy) = self.retry_policy {
            return match policy {
                RetryPolicy::Constant(backoff) => send_with_backoff(self.client, backoff).await,
                RetryPolicy::Exponential(backoff) => send_with_backoff(self.client, backoff).await,
                RetryPolicy::Fibonacci(backoff) => send_with_backoff(self.client, backoff).await,
            };
        }

        self.send_once().await
    }

    /// Sets the retry policy used when this request is sent.
    #[cfg(feature = "retry")]
    pub fn retry(mut self, policy: impl Into<RetryPolicy>) -> Self
    where
        T: HttpTransport,
    {
        self.retry_policy = Some(policy.into());
        self
    }

    pub(super) async fn send_once(&self) -> Result<AccessToken, ClientError<T::Error>> {
        let config = &self.client.config;
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("grant_type", "client_credentials");
        form.append_pair("client_id", config.client_id());
        form.append_pair("client_secret", config.client_secret().expose_secret());
        form.append_pair("audience", config.audience());

        let request = Request::post(config.token_url().as_str())
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(form.finish().into_bytes())?;
        let response = self
            .client
            .transport
            .execute(request)
            .await
            .map_err(ClientError::Transport)?;

        if !response.status().is_success() {
            return Err(ClientError::HttpStatus {
                status: response.status(),
                body: String::from_utf8_lossy(response.body()).into_owned(),
            });
        }

        let token: TokenResponse = serde_json::from_slice(response.body())?;
        Ok(AccessToken::new(
            token.access_token,
            token.token_type,
            token.expires_in,
        ))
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
    (|| async { TokenRequestBuilder::new(client).send_once().await })
        .retry(backoff)
        .sleep(FuturesTimerSleeper)
        .when(is_retryable)
        .await
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    token_type: String,
    expires_in: u64,
}
