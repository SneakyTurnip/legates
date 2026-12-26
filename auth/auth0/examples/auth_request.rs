use std::path::Path;
use std::{env, error::Error};
use std::time::Duration;
#[cfg(feature = "retry")]
use legates_auth0::client::retry::policy::ExponentialBuilder;
use legates_auth0::client::{Auth0Client, config::Config};

fn required_env(name: &'static str) -> Result<String, Box<dyn Error>> {
    env::var(name).map_err(|_| format!("missing required environment variable {name}").into())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let env_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".env");
    dotenvy::from_path(env_path)?;

    let config = Config::new(
        required_env("client__domain")?,
        required_env("client__id")?,
        required_env("client__secret")?,
        required_env("client__audience")?,
    )?;
    #[cfg(not(feature = "retry"))]
    let client = Auth0Client::new(config);
    #[cfg(feature = "retry")]
    let client = Auth0Client::new(config)
        .add_retry_policy(
            ExponentialBuilder::default()
                .with_min_delay(Duration::from_millis(200))
                .with_max_delay(Duration::from_secs(1))
                .with_max_times(5)
                .with_factor(2.0)
                .with_jitter()
        );

    let token = client.send().await?;
    println!(
        "Auth0 token request succeeded; token expires in {} seconds.",
        token.expires_in()
    );

    Ok(())
}
