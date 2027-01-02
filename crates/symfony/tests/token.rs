//! `unserialize()` of the token that the firewall keeps in the session.
//!
//! Upstream: none

#![expect(clippy::unwrap_used, reason = "a panic is a test failure")]

use php_class::prelude::*;

/// `serialize(new UsernamePasswordToken(new InMemoryUser('ann', null), 'admin', ['ROLE_A']))`
/// in PHP, as base64.
const SERIALIZED: &str = include_str!("recorded/token.txt");

#[test]
fn a_token_of_the_session_is_read() {
    symfony_objects::declare();
    let serialized = php::base64_decode(&[&SERIALIZED.trim_end().into()]).unwrap();

    let token = php::unserialize(&[&serialized]).unwrap();

    let user = token.call("getUser", &[]).unwrap();
    assert_eq!(user.call("getUserIdentifier", &[]).unwrap(), "ann".into());
}
