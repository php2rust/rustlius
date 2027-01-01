//! `new UsernamePasswordToken(...)`.
//!
//! Upstream: symfony/security-core Authentication/Token/UsernamePasswordToken.php

use php_class::prelude::*;
use php_class::service::register_constructor;
use symfony_security_core::authentication::token::UsernamePasswordToken;
use symfony_security_core::authentication::token::token_interface::token_value;
use symfony_security_core::user::user_interface::{USER_INTERFACE, user_of};

/// The name of the class.
const TOKEN: &str = r"Symfony\Component\Security\Core\Authentication\Token\UsernamePasswordToken";

/// Registers the constructor.
pub fn declare() {
    register_constructor(TOKEN, token);
}

/// `__construct($user, $firewallName, $roles)`.
fn token(arguments: &[Value]) -> Outcome {
    let none = Value::Null;
    let user = arguments.first().unwrap_or(&none);
    let Some(user) = user_of(user) else {
        let message = format!(
            "{TOKEN}::__construct(): Argument #1 ($user) must be of type {USER_INTERFACE}, {} given",
            user.debug_type()
        );
        return Err(Thrown::new("TypeError", message, 0));
    };
    let firewall = arguments.get(1).map(Value::text).transpose()?;
    let roles = arguments.get(2).map(php::values).transpose()?;
    let roles: Result<Vec<String>, Thrown> = roles.iter().flatten().map(Value::text).collect();
    let token = UsernamePasswordToken::new(user, &firewall.unwrap_or_default(), roles?);
    let token = token.map_err(|error| error.to_thrown())?;
    Ok(token_value(&token.into_ref()))
}
