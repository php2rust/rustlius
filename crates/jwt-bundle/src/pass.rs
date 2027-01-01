//! The compiler passes.
//!
//! Upstream: lexik/jwt-authentication-bundle DependencyInjection/Compiler

use php2rs_compatibility_tools::value::Value;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::compiler::find_and_sort_tagged_services;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::OPEN_API;

/// The tag of a service that adds values to a token.
pub const ENRICHMENT: &str = "lexik_jwt_authentication.payload_enrichment";
const TOKEN_COMMAND: &str = "lexik_jwt_authentication.generate_token_command";
const CONTEXT_LISTENER: &str = "security.context_listener";

/// `WireGenerateTokenCommandPass`.
pub fn wire_token_command(container: &mut ContainerBuilder) -> Result<()> {
    if container.has_definition(TOKEN_COMMAND) && container.has_definition(CONTEXT_LISTENER) {
        let providers = container.get_definition(CONTEXT_LISTENER)?.argument(1)?;
        container
            .get_definition(TOKEN_COMMAND)?
            .replace_argument(1, providers)?;
    }
    Ok(())
}

/// `CollectPayloadEnrichmentsPass`. The service has the name of the tag.
pub fn collect_enrichments(container: &mut ContainerBuilder) -> Result<()> {
    if container.has_definition(ENRICHMENT) {
        let enrichments = find_and_sort_tagged_services(ENRICHMENT, container, &[])?;
        container
            .get_definition(ENRICHMENT)?
            .replace_argument(0, enrichments)?;
    }
    Ok(())
}

/// `ApiPlatformOpenApiPass`: the address and the fields of the first
/// firewall with `json_login`.
pub fn describe_sign_in(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has_definition(OPEN_API) || !container.has_parameter("security.firewalls") {
        return Ok(());
    }
    let firewalls = container.get_parameter("security.firewalls")?;
    let options = firewalls
        .as_array()
        .into_iter()
        .flat_map(php2rs_compatibility_tools::value::PhpArray::values)
        .map(|name| format!("security.authenticator.json_login.{}", config::string(name)))
        .find(|id| container.has_definition(id))
        .map(|id| container.get_definition(&id)?.argument(4))
        .transpose()?
        .unwrap_or(Value::Null);
    let factory = container.get_definition(OPEN_API)?;
    if !factory.argument(1)?.is_truthy() {
        let check_path = config::at(&options, "check_path");
        if !check_path.is_truthy() {
            container.remove_definition(OPEN_API);
            return Ok(());
        }
        factory.replace_argument(1, check_path.clone())?;
    }
    for (index, option, default) in [
        (2, "username_path", "username"),
        (3, "password_path", "password"),
    ] {
        if !factory.argument(index)?.is_truthy() {
            let value = match config::at(&options, option) {
                Value::Null => Value::from(default),
                value => value.clone(),
            };
            factory.replace_argument(index, value)?;
        }
    }
    Ok(())
}
