use thiserror::Error;

/// Invalid token-manager configuration.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum ManagerConfigError {
    #[error("refresh-before-expiry percentage must be between 0 and 99")]
    InvalidRefreshPercent,
    #[error("refresh retry interval must be greater than zero")]
    ZeroRetryInterval,
}
