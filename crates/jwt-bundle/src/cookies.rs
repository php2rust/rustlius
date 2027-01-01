//! The cookies that hold a token.
//!
//! Upstream: lexik/jwt-authentication-bundle DependencyInjection/LexikJWTAuthenticationExtension.php

use package_bundle::Services;
use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::argument::IteratorArgument;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

const PROVIDER: &str = "lexik_jwt_authentication.cookie_provider";

/// One service for each cookie of `set_cookies`.
pub fn add(config: &PhpArray, services: &Services<'_>) -> Result<()> {
    services.load("cookie")?;
    let mut container = services.container();
    let mut providers = Vec::new();
    for (name, cookie) in &config::array(config, "set_cookies") {
        let cookie = cookie.as_array().cloned().unwrap_or_default();
        let name = config::key(name);
        let id = format!("{PROVIDER}.{name}");
        let provider = container.set_definition(&id, Definition::child(PROVIDER))?;
        provider
            .replace_argument(0, name)?
            .replace_argument(1, lifetime(config, &cookie))?;
        let options = [
            "samesite",
            "path",
            "domain",
            "secure",
            "httpOnly",
            "split",
            "partitioned",
        ];
        for (index, option) in (2_i64..).zip(options) {
            provider.replace_argument(index, config::get(&cookie, option).clone())?;
        }
        providers.push(reference(id));
    }
    let providers = IteratorArgument::new(PhpArray::list(providers));
    container
        .get_definition(crate::SUCCESS_HANDLER)?
        .replace_argument(2, Value::from(providers))?;
    Ok(())
}

/// The lifetime of the cookie, else that of the token.
fn lifetime(config: &PhpArray, cookie: &PhpArray) -> Value {
    if config::isset(cookie, "lifetime") {
        config::get(cookie, "lifetime").clone()
    } else if config::truthy(config, "token_ttl") {
        config::get(config, "token_ttl").clone()
    } else {
        Value::from(0)
    }
}
