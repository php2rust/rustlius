//! The key `jwt` of a firewall and the user provider `lexik_jwt`.
//!
//! Upstream: lexik/jwt-authentication-bundle DependencyInjection/Security/Factory

use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::Error as ConfigError;
use symfony_config::definition::builder::ArrayNodeDefinition;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::{Error, Result};
use symfony_security_bundle::dependency_injection::security::factory::AuthenticatorFactoryInterface;
use symfony_security_bundle::dependency_injection::security::factory::authenticator_factory_interface::Authenticators;
use symfony_security_bundle::dependency_injection::security::user_provider::UserProviderFactoryInterface;

const USER: &str = "Lexik\\Bundle\\JWTAuthenticationBundle\\Security\\User\\JWTUser";
const USER_INTERFACE: &str =
    "Lexik\\Bundle\\JWTAuthenticationBundle\\Security\\User\\JWTUserInterface";

/// `JWTAuthenticatorFactory`.
#[derive(Debug)]
pub struct JwtAuthenticatorFactory;

impl AuthenticatorFactoryInterface for JwtAuthenticatorFactory {
    fn get_priority(&self) -> i64 {
        -10
    }

    fn get_key(&self) -> &'static str {
        "jwt"
    }

    fn add_configuration(&self, builder: &ArrayNodeDefinition) -> Result<(), ConfigError> {
        let options = builder.children();
        options.scalar_node("provider")?.default_null()?;
        options
            .scalar_node("authenticator")?
            .default_value("lexik_jwt_authentication.security.jwt_authenticator")?;
        Ok(())
    }

    fn create_authenticator(
        &self,
        container: &mut ContainerBuilder,
        firewall_name: &str,
        config: &PhpArray,
        user_provider_id: Option<&str>,
    ) -> Result<Authenticators> {
        let id = format!("security.authenticator.jwt.{firewall_name}");
        let provider = if config::truthy(config, "provider") {
            let name = config::string(config::get(config, "provider"));
            format!("security.user.provider.concrete.{name}")
        } else {
            user_provider_id.unwrap_or_default().to_owned()
        };
        let parent = config::string(config::get(config, "authenticator"));
        container
            .set_definition(&id, Definition::child(&parent))?
            .replace_argument(3, reference(provider))?;
        Ok(Authenticators::One(id))
    }
}

/// `JWTUserFactory`. The class is checked when the service is made,
/// because the configuration does not know the classes.
#[derive(Debug)]
pub struct JwtUserFactory;

impl UserProviderFactoryInterface for JwtUserFactory {
    fn create(&self, container: &mut ContainerBuilder, id: &str, config: &PhpArray) -> Result<()> {
        let class = config::string(config::get(config, "class"));
        if class != USER && !container.class_registry().is_a(&class, USER_INTERFACE) {
            return Err(Error::invalid_argument(format!(
                "The \"{class}\" class must implement {USER_INTERFACE} for using the \"lexik_jwt\" user provider."
            )));
        }
        let parent = Definition::child("lexik_jwt_authentication.security.jwt_user_provider");
        container
            .set_definition(id, parent)?
            .replace_argument(0, class)?;
        Ok(())
    }

    fn get_key(&self) -> &'static str {
        "lexik_jwt"
    }

    fn add_configuration(&self, node: &ArrayNodeDefinition) -> Result<(), ConfigError> {
        node.children()
            .scalar_node("class")?
            .cannot_be_empty()?
            .default_value(USER)?;
        Ok(())
    }
}
