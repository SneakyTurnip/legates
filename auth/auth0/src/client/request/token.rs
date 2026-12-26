//! Client-credentials token request builder.

use std::collections::BTreeSet;

use http::{Request, header};
use secrecy::ExposeSecret;
use serde::Deserialize;
use url::form_urlencoded;

use super::super::{auth0_client::Auth0Client, error::ClientError, transport::HttpTransport};
use super::access_token::AccessToken;

/// Builder for an Auth0 client-credentials token request.
#[derive(Debug)]
pub struct TokenRequestBuilder<'client, T> {
    client: &'client Auth0Client<T>,
    scopes: BTreeSet<String>,
}

impl<'client, T> TokenRequestBuilder<'client, T>
where
    T: HttpTransport,
{
    pub(in crate::client) fn new(client: &'client Auth0Client<T>) -> Self {
        Self {
            client,
            scopes: BTreeSet::new(),
        }
    }

    /// Adds a scope to the request. Multiple scopes are joined with spaces.
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scopes.insert(scope.into());
        self
    }

    /// Adds multiple scopes to the request.
    pub fn scopes<I, S>(mut self, scopes: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.scopes.extend(scopes.into_iter().map(Into::into));
        self
    }

    /// Sends the request and returns the access token.
    pub async fn send(self) -> Result<AccessToken, ClientError<T::Error>> {
        let config = &self.client.config;
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("grant_type", "client_credentials");
        form.append_pair("client_id", config.client_id());
        form.append_pair("client_secret", config.client_secret().expose_secret());
        form.append_pair("audience", config.audience());
        if !self.scopes.is_empty() {
            let scopes = self.scopes.iter().map(String::as_str).collect::<Vec<_>>();
            form.append_pair("scope", &scopes.join(" "));
        }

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
            token.scope,
        ))
    }
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    token_type: String,
    expires_in: u64,
    scope: Option<String>,
}
