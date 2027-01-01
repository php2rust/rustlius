//! The places of a request where a token can be.
//!
//! Upstream: lexik/jwt-authentication-bundle DependencyInjection/LexikJWTAuthenticationExtension.php

use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// The section of the configuration, and the options that are the
/// arguments of its service.
const EXTRACTORS: [(&str, &[&str]); 4] = [
    ("authorization_header", &["prefix", "name"]),
    ("query_parameter", &["name"]),
    ("cookie", &["name"]),
    ("split_cookie", &["cookies"]),
];

/// `createTokenExtractors()`: the services of the sections that are on.
pub fn create(container: &ContainerBuilder, extractors: &PhpArray) -> Result<PhpArray> {
    let mut services = Vec::new();
    for (name, options) in EXTRACTORS {
        let section = config::array(extractors, name);
        if !config::truthy(&section, "enabled") {
            continue;
        }
        let id = format!("lexik_jwt_authentication.extractor.{name}_extractor");
        let definition = container.get_definition(&id)?;
        for (index, option) in (0_i64..).zip(options) {
            definition.replace_argument(index, config::get(&section, option).clone())?;
        }
        services.push(reference(id));
    }
    Ok(PhpArray::list(services))
}
