//! Client-credentials token request implementation.

use http::{Request, header};
use secrecy::ExposeSecret;
use serde::Deserialize;
use url::form_urlencoded;

use super::super::{auth0_client::Auth0Client, error::ClientError, request::AccessToken};
use crate::client::transport::HttpTransport;

pub(in crate::client) async fn send_token<T>(
    client: &Auth0Client<T>,
) -> Result<AccessToken, ClientError<T::Error>>
where
    T: HttpTransport,
{
    let config = &client.config;
    let body = {
        let mut form = form_urlencoded::Serializer::new(String::new());
        form.append_pair("grant_type", "client_credentials");
        form.append_pair("client_id", config.client_id());
        form.append_pair("client_secret", config.client_secret().expose_secret());
        form.append_pair("audience", config.audience());
        form.finish().into_bytes()
    };

    let request = Request::post(config.token_url().as_str())
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(body)?;
    let response = client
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

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    token_type: String,
    expires_in: u64,
}
