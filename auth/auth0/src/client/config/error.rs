use thiserror::Error;

/// Errors returned when an Auth0 config value is invalid.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid Auth0 domain: {0}")]
    InvalidDomain(#[source] url::ParseError),
    #[error("Auth0 domain must use http or https and must not contain a path, query, or fragment")]
    InvalidDomainUrl,
    #[error("{field} must not be empty")]
    EmptyField { field: &'static str },
}
