//! Backoff policies accepted by the token request builder.

use std::error::Error;

use crate::client::error::ClientError;
use http::StatusCode;

pub use backon::{BackoffBuilder, ConstantBuilder, ExponentialBuilder, FibonacciBuilder};

/// A built-in backoff strategy for token requests.
#[derive(Clone, Copy, Debug)]
pub enum RetryPolicy {
    /// Retry at a fixed interval.
    Constant(ConstantBuilder),
    /// Retry with an exponentially increasing interval.
    Exponential(ExponentialBuilder),
    /// Retry with Fibonacci intervals.
    Fibonacci(FibonacciBuilder),
}

impl From<ConstantBuilder> for RetryPolicy {
    fn from(policy: ConstantBuilder) -> Self {
        Self::Constant(policy)
    }
}

impl From<ExponentialBuilder> for RetryPolicy {
    fn from(policy: ExponentialBuilder) -> Self {
        Self::Exponential(policy)
    }
}

impl From<FibonacciBuilder> for RetryPolicy {
    fn from(policy: FibonacciBuilder) -> Self {
        Self::Fibonacci(policy)
    }
}

pub(crate) fn is_retryable<E>(error: &ClientError<E>) -> bool
where
    E: Error + 'static,
{
    match error {
        ClientError::Transport(_) => true,
        ClientError::HttpStatus { status, .. } => {
            *status == StatusCode::REQUEST_TIMEOUT
                || *status == StatusCode::TOO_MANY_REQUESTS
                || status.is_server_error()
        }
        ClientError::Decode(_) | ClientError::Request(_) => false,
    }
}
