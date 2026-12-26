use rstest::rstest;
use secrecy::ExposeSecret;

use crate::client::request::access_token::AccessToken;

#[rstest]
fn stores_token_value_and_metadata() {
    let token = AccessToken::new("access-token".to_owned(), "Bearer".to_owned(), 3600);

    assert_eq!(token.value().expose_secret(), "access-token");
    assert_eq!(token.token_type(), "Bearer");
    assert_eq!(token.expires_in(), 3600);
}

#[rstest]
fn debug_redacts_token_value() {
    let token = AccessToken::new("access-token".to_owned(), "Bearer".to_owned(), 3600);

    let debug = format!("{token:?}");
    assert!(debug.contains("REDACTED"));
    assert!(!debug.contains("access-token"));
}
