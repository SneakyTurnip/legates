use std::path::Path;
use std::{env, error::Error};

use legates_auth0::client::{Auth0Client, config::Config, transport::ReqwestTransport};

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
    let client = Auth0Client::new(config, ReqwestTransport::default());

    let token = client.client_credentials().send().await?;
    println!(
        "Auth0 token request succeeded; token expires in {} seconds.",
        token.expires_in()
    );

    Ok(())
}
