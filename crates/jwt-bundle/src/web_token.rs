//! Tokens of web-token/jwt-bundle.
//!
//! Upstream: lexik/jwt-authentication-bundle DependencyInjection/LexikJWTAuthenticationExtension.php

use package_bundle::Services;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

/// `processWithWebTokenConfig()`.
pub fn add(config: &PhpArray, services: &Services<'_>) -> Result<()> {
    let issuance = config::array(config, "access_token_issuance");
    let verification = config::array(config, "access_token_verification");
    let issues = config::truthy(&issuance, "enabled");
    let verifies = config::truthy(&verification, "enabled");
    if !issues && !verifies {
        return Ok(());
    }
    services.load("web_token")?;
    if issues {
        services.load("web_token_issuance")?;
        let builder = services
            .container()
            .get_definition("lexik_jwt_authentication.access_token_builder")?;
        let signature = config::array(&issuance, "signature");
        replace(&builder, 3, &signature, &["algorithm", "key"])?;
        let encryption = config::array(&issuance, "encryption");
        if config::truthy(&encryption, "enabled") {
            let options = [
                "key_encryption_algorithm",
                "content_encryption_algorithm",
                "key",
            ];
            replace(&builder, 5, &encryption, &options)?;
        }
    }
    if verifies {
        services.load("web_token_verification")?;
        let loader = services
            .container()
            .get_definition("lexik_jwt_authentication.access_token_loader")?;
        let signature = config::array(&verification, "signature");
        let options = [
            "claim_checkers",
            "header_checkers",
            "mandatory_claims",
            "allowed_algorithms",
            "keyset",
        ];
        replace(&loader, 3, &signature, &options)?;
        let encryption = config::array(&verification, "encryption");
        if config::truthy(&encryption, "enabled") {
            let options = [
                "continue_on_decryption_failure",
                "header_checkers",
                "allowed_key_encryption_algorithms",
                "allowed_content_encryption_algorithms",
                "keyset",
            ];
            replace(&loader, 8, &encryption, &options)?;
        } else {
            for index in 8_i64..=12 {
                loader.replace_argument(index, Value::Null)?;
            }
        }
    }
    Ok(())
}

/// Put the values of `options` in the arguments from `first`.
fn replace(
    definition: &Definition,
    first: i64,
    section: &PhpArray,
    options: &[&str],
) -> Result<()> {
    for (index, option) in (first..).zip(options) {
        definition.replace_argument(index, config::get(section, option).clone())?;
    }
    Ok(())
}
