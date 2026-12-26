use std::time::Duration;

use super::error::ManagerConfigError;

/// Settings for when the cached token should be refreshed.
#[derive(Clone, Copy, Debug)]
pub struct ManagerConfig {
    /// Percent of the token lifetime to leave before starting a refresh.
    /// Must be between 0 and 99.
    pub refresh_before_expiry_percent: u8,
    /// Delay between failed background refresh attempts. Must be nonzero.
    pub retry_interval: Duration,
}

impl Default for ManagerConfig {
    fn default() -> Self {
        Self {
            refresh_before_expiry_percent: 10,
            retry_interval: Duration::from_secs(30),
        }
    }
}

impl ManagerConfig {
    pub(super) fn validate(self) -> Result<(), ManagerConfigError> {
        if self.refresh_before_expiry_percent > 99 {
            return Err(ManagerConfigError::InvalidRefreshPercent);
        }
        if self.retry_interval.is_zero() {
            return Err(ManagerConfigError::ZeroRetryInterval);
        }
        Ok(())
    }
}
