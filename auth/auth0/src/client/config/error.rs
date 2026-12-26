use thiserror::Error;

/// Errors returned when an Auth0 config value is invalid.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid Auth0 domain: {0}")]
    InvalidDomain(#[source] url::ParseError),
    #[error("Auth0 domain must be a bare hostname without a port, path, query, or fragment")]
    InvalidDomainUrl,
    #[error("could not parse token endpoint URL: {0}")]
    TokenEndpointParse(#[source] url::ParseError),
    #[error(
        "token endpoint must be an absolute HTTP or HTTPS URL without credentials, query, or fragment"
    )]
    InvalidTokenEndpoint,
    #[error("{field} must not be empty")]
    EmptyField { field: &'static str },
}
