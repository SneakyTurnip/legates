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
    token_endpoint: Url,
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
        Self::new_with_formatter(
            domain,
            client_id,
            client_secret,
            audience,
            default_token_endpoint,
        )
    }

    /// Creates a config using a custom token endpoint formatter.
    ///
    /// The formatter receives the normalized Auth0 domain and returns the
    /// complete token endpoint URL. All config fields and the returned URL
    /// are validated in the same way as [`Config::new`].
    pub fn new_with_formatter(
        domain: impl Into<String>,
        client_id: impl Into<String>,
        client_secret: impl Into<SecretString>,
        audience: impl Into<String>,
        token_endpoint_formatter: impl FnOnce(&str) -> Result<Url, ConfigError>,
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
        let token_endpoint = token_endpoint_formatter(&domain)?;
        validate_token_endpoint(&token_endpoint)?;

        Ok(Self {
            domain,
            token_endpoint,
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
    pub fn token_url(&self) -> &Url {
        &self.token_endpoint
    }
}

fn default_token_endpoint(domain: &str) -> Result<Url, ConfigError> {
    Url::parse(&format!("https://{domain}/oauth/token")).map_err(ConfigError::TokenEndpointParse)
}

fn validate_token_endpoint(endpoint: &Url) -> Result<(), ConfigError> {
    if !matches!(endpoint.scheme(), "http" | "https")
        || endpoint.host_str().is_none()
        || !endpoint.username().is_empty()
        || endpoint.password().is_some()
        || endpoint.query().is_some()
        || endpoint.fragment().is_some()
    {
        return Err(ConfigError::InvalidTokenEndpoint);
    }

    Ok(())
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
