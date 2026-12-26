//! Configuration for an Auth0 client-credentials flow.

use secrecy::ExposeSecret;
use url::Url;

mod error;
pub use error::ConfigError;
pub use secrecy::SecretString;

/// Credentials and API audience used to request Auth0 access tokens.
///
/// A bare Auth0 tenant domain such as `example.eu.auth0.com` is accepted and
/// treated as HTTPS. `audience` is kept as a string because API identifiers
/// are not required to be URLs, even though Auth0's Management API uses one.
#[derive(Clone, Debug)]
pub struct Config {
    domain: String,
    client_id: String,
    client_secret: SecretString,
    audience: String,
}

impl Config {
    /// Creates a config for an Auth0 client-credentials request.
    pub fn new(
        domain: impl Into<String>,
        client_id: impl Into<String>,
        client_secret: impl Into<SecretString>,
        audience: impl Into<String>,
    ) -> Result<Self, ConfigError> {
        let domain = domain.into();
        let domain = normalize_domain(&domain)?;
        let client_id = non_empty("client_id", client_id.into())?;
        let client_secret = client_secret.into();
        if client_secret.expose_secret().trim().is_empty() {
            return Err(ConfigError::EmptyField {
                field: "client_secret",
            });
        }
        let audience = non_empty("audience", audience.into())?;

        Ok(Self {
            domain,
            client_id,
            client_secret,
            audience,
        })
    }

    /// Auth0 tenant hostname, such as `example.eu.auth0.com`.
    pub fn domain(&self) -> &str {
        &self.domain
    }

    /// M2M application's client ID.
    pub fn client_id(&self) -> &str {
        &self.client_id
    }

    /// M2M application's client secret.
    pub fn client_secret(&self) -> &SecretString {
        &self.client_secret
    }

    /// API identifier requested as the token audience.
    pub fn audience(&self) -> &str {
        &self.audience
    }

    /// URL used to request a token with the client-credentials grant.
    pub fn token_url(&self) -> Url {
        Url::parse(&format!("https://{}/oauth/token", self.domain))
            .expect("the validated Auth0 hostname produces a valid token URL")
    }
}

fn normalize_domain(domain: &str) -> Result<String, ConfigError> {
    let domain = domain.trim();

    if domain.is_empty() {
        return Err(ConfigError::EmptyField { field: "domain" });
    }

    let url = Url::parse(&format!("https://{domain}")).map_err(ConfigError::InvalidDomain)?;

    if url.host_str().is_none()
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(ConfigError::InvalidDomainUrl);
    }

    Ok(url.host_str().expect("host was checked above").to_owned())
}

fn non_empty(field: &'static str, value: String) -> Result<String, ConfigError> {
    if value.trim().is_empty() {
        Err(ConfigError::EmptyField { field })
    } else {
        Ok(value)
    }
}
