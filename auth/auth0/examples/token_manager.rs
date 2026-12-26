use std::{env, error::Error, path::Path, time::Duration};

use legates_auth0::client::{
    Auth0Client,
    config::Config,
    manager::{ManagerConfig, TokenManager},
    retry::policy::ExponentialBuilder,
};
use tracing_subscriber::EnvFilter;

fn required_env(name: &'static str) -> Result<String, Box<dyn Error>> {
    env::var(name).map_err(|_| format!("missing required environment variable {name}").into())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("legates_auth0=debug,token_manager=debug,info")),
        )
        .init();

    let env_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".env");
    dotenvy::from_path(env_path)?;

    let auth_config = Config::new(
        required_env("client__domain")?,
        required_env("client__id")?,
        required_env("client__secret")?,
        required_env("client__audience")?,
    )?;
    let client = Auth0Client::new(auth_config).add_retry_policy(
        ExponentialBuilder::default()
            .with_min_delay(Duration::from_millis(200))
            .with_max_delay(Duration::from_secs(1))
            .with_max_times(5)
            .with_factor(2.0)
            .with_jitter(),
    );
    let manager_config = ManagerConfig::default();
    let (tokens, refresh_job) =
        TokenManager::new_with_config(client, manager_config).run_with_refresh()?;

    tracing::info!("running token refresh job for 30 seconds");
    match tokio::time::timeout(Duration::from_secs(35), refresh_job).await {
        Err(_) => {
            tracing::info!("20 second observation period finished; refresh job was cancelled")
        }
        Ok(Ok(())) => tracing::info!("refresh job finished"),
        Ok(Err(error)) => return Err(error.into()),
    }

    match tokens.get_token() {
        Some(token) => tracing::info!(
            token_type = token.token_type(),
            expires_in_secs = token.expires_in(),
            "a valid token is available from the handle"
        ),
        None => tracing::warn!("no valid token is available from the handle"),
    }

    Ok(())
}
