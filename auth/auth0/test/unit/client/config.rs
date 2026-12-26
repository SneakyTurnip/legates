use legates_auth0::client::config::{Config, ConfigError, SecretString};
use rstest::{fixture, rstest};
use secrecy::ExposeSecret;
use url::Url;

const DOMAIN: &str = "dev-sam-hughes.uk.auth0.com";
const CLIENT_ID: &str = "client-id";
const CLIENT_SECRET: &str = "client-secret";
const AUDIENCE: &str = "https://dev-sam-hughes.uk.auth0.com/api/v2/";

#[fixture]
fn config() -> Config {
    Config::new(DOMAIN, CLIENT_ID, CLIENT_SECRET.to_owned(), AUDIENCE).unwrap()
}

#[rstest]
fn stores_config_values(config: Config) {
    assert_eq!(config.domain(), DOMAIN);
    assert_eq!(config.client_id(), CLIENT_ID);
    assert_eq!(config.client_secret().expose_secret(), CLIENT_SECRET);
    assert_eq!(config.audience(), AUDIENCE);
}

#[rstest]
fn builds_auth0_token_url(config: Config) {
    assert_eq!(
        config.token_url().as_str(),
        "https://dev-sam-hughes.uk.auth0.com/oauth/token"
    );
}

#[rstest]
fn uses_a_custom_token_endpoint_formatter() {
    let endpoint = Url::parse("http://127.0.0.1:43127/oauth/token").unwrap();
    let config = Config::new_with_formatter(
        DOMAIN,
        CLIENT_ID,
        CLIENT_SECRET.to_owned(),
        AUDIENCE,
        |_| Ok(endpoint.clone()),
    )
    .unwrap();

    assert_eq!(config.token_url(), &endpoint);
}

#[rstest]
fn returns_formatter_url_parse_errors() {
    let result = Config::new_with_formatter(
        DOMAIN,
        CLIENT_ID,
        CLIENT_SECRET.to_owned(),
        AUDIENCE,
        |_| Url::parse("not a URL").map_err(ConfigError::TokenEndpointParse),
    );

    assert!(matches!(result, Err(ConfigError::TokenEndpointParse(_))));
}

#[rstest]
#[case::unsupported_scheme("ftp://tenant.auth0.com/oauth/token")]
#[case::no_host("file:///oauth/token")]
#[case::username("https://user@tenant.auth0.com/oauth/token")]
#[case::password("https://user:password@tenant.auth0.com/oauth/token")]
#[case::query("https://tenant.auth0.com/oauth/token?extra=value")]
#[case::fragment("https://tenant.auth0.com/oauth/token#fragment")]
fn rejects_invalid_formatted_token_endpoints(#[case] endpoint: &str) {
    let endpoint = Url::parse(endpoint).unwrap();
    let result = Config::new_with_formatter(
        DOMAIN,
        CLIENT_ID,
        CLIENT_SECRET.to_owned(),
        AUDIENCE,
        |_| Ok(endpoint),
    );

    assert!(matches!(result, Err(ConfigError::InvalidTokenEndpoint)));
}

#[rstest]
fn accepts_an_existing_secret_string() {
    let secret = SecretString::from(CLIENT_SECRET);

    let config = Config::new(DOMAIN, CLIENT_ID, secret, AUDIENCE).unwrap();

    assert_eq!(config.client_secret().expose_secret(), CLIENT_SECRET);
}

#[rstest]
fn trims_surrounding_whitespace_from_domain() {
    let config = Config::new(
        "  dev-sam-hughes.uk.auth0.com  ",
        CLIENT_ID,
        CLIENT_SECRET.to_owned(),
        AUDIENCE,
    )
    .unwrap();

    assert_eq!(config.domain(), DOMAIN);
}

#[rstest]
fn debug_redacts_the_client_secret(config: Config) {
    let debug = format!("{config:?}");

    assert!(debug.contains("REDACTED"));
    assert!(!debug.contains(CLIENT_SECRET));
}

#[rstest]
#[case::domain("", CLIENT_ID, CLIENT_SECRET, AUDIENCE, "domain")]
#[case::client_id(DOMAIN, "", CLIENT_SECRET, AUDIENCE, "client_id")]
#[case::client_secret(DOMAIN, CLIENT_ID, "", AUDIENCE, "client_secret")]
#[case::audience(DOMAIN, CLIENT_ID, CLIENT_SECRET, "", "audience")]
#[case::whitespace_domain("   ", CLIENT_ID, CLIENT_SECRET, AUDIENCE, "domain")]
#[case::whitespace_client_id(DOMAIN, "   ", CLIENT_SECRET, AUDIENCE, "client_id")]
#[case::whitespace_client_secret(DOMAIN, CLIENT_ID, "   ", AUDIENCE, "client_secret")]
#[case::whitespace_audience(DOMAIN, CLIENT_ID, CLIENT_SECRET, "   ", "audience")]
fn rejects_empty_values(
    #[case] domain: &str,
    #[case] client_id: &str,
    #[case] client_secret: &str,
    #[case] audience: &str,
    #[case] field: &'static str,
) {
    assert!(matches!(
        Config::new(domain, client_id, client_secret.to_owned(), audience),
        Err(ConfigError::EmptyField { field: actual }) if actual == field
    ));
}

#[rstest]
#[case::scheme("https://tenant.auth0.com")]
#[case::port("tenant.auth0.com:8443")]
#[case::path("tenant.auth0.com/path")]
#[case::query("tenant.auth0.com?query=value")]
#[case::fragment("tenant.auth0.com#fragment")]
#[case::username("user@tenant.auth0.com")]
#[case::password("user:password@tenant.auth0.com")]
fn rejects_values_that_are_not_bare_domains(#[case] domain: &str) {
    assert!(matches!(
        Config::new(domain, CLIENT_ID, CLIENT_SECRET.to_owned(), AUDIENCE),
        Err(ConfigError::InvalidDomainUrl)
    ));
}

#[rstest]
fn reports_a_url_parse_error_for_an_invalid_authority() {
    assert!(matches!(
        Config::new("[", CLIENT_ID, CLIENT_SECRET.to_owned(), AUDIENCE),
        Err(ConfigError::InvalidDomain(_))
    ));
}
