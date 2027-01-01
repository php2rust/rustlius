//! Port of lexik/jwt-authentication-bundle: sign in with a JSON Web
//! Token.
//!
//! Upstream: lexik/jwt-authentication-bundle

mod configuration;
mod cookies;
mod extractors;
mod pass;
mod security;
mod web_token;

use std::sync::Arc;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::{Error, Result};
use symfony_security_bundle::dependency_injection::SecurityExtension;

const ENCODER: &str = "lexik_jwt_authentication.encoder";
const KEY_LOADER: &str = "lexik_jwt_authentication.key_loader";
const KEYPAIR_COMMAND: &str = "lexik_jwt_authentication.generate_keypair_command";
/// The service that answers after a sign-in.
const SUCCESS_HANDLER: &str = "lexik_jwt_authentication.handler.authentication_success";
const OPEN_API: &str = "lexik_jwt_authentication.api_platform.openapi.factory";
const API_PLATFORM: &str = "ApiPlatformBundle";

/// The bundle of lexik/jwt-authentication-bundle.
#[derive(Debug)]
pub struct JwtAuthenticationBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for JwtAuthenticationBundle {
    const CLASS: &'static str =
        "Lexik\\Bundle\\JWTAuthenticationBundle\\LexikJWTAuthenticationBundle";
    const EXTENSION: &'static str = "Lexik\\Bundle\\JWTAuthenticationBundle\\DependencyInjection\\LexikJWTAuthenticationExtension";
    const PATH: &'static str = "lexik/jwt-authentication-bundle";
    const CONFIG: &'static str = "Resources/config";
    const FILES: &'static Dir<'static> = &FILES;

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(
            container,
            &[
                (
                    "Lexik\\Bundle\\JWTAuthenticationBundle\\DependencyInjection\\Compiler\\WireGenerateTokenCommandPass",
                    pass::wire_token_command,
                ),
                (
                    "Lexik\\Bundle\\JWTAuthenticationBundle\\DependencyInjection\\Compiler\\ApiPlatformOpenApiPass",
                    pass::describe_sign_in,
                ),
                (
                    "Lexik\\Bundle\\JWTAuthenticationBundle\\DependencyInjection\\Compiler\\CollectPayloadEnrichmentsPass",
                    pass::collect_enrichments,
                ),
            ],
        )?;
        let extension = container.get_extension("security")?;
        let security = SecurityExtension::of(extension.as_ref())
            .ok_or_else(|| Error::logic("The extension \"security\" is not SecurityBundle's."))?;
        security.add_user_provider_factory(Arc::new(security::JwtUserFactory));
        security.add_authenticator_factory(Arc::new(security::JwtAuthenticatorFactory));
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        for file in [
            "jwt_manager",
            "key_loader",
            "lcobucci",
            "response_interceptor",
            "token_authenticator",
            "token_extractor",
        ] {
            services.load(file)?;
        }
        if !config::truthy(config, "public_key") && !config::truthy(config, "secret_key") {
            return Err(Error::invalid_argument(
                "You must either configure a \"public_key\" or a \"secret_key\".",
            ));
        }
        add_keys(&mut services.container(), config)?;
        add_sign_in(&services.container(), config)?;
        if config::truthy(config, "set_cookies") {
            cookies::add(config, services)?;
        }
        add_commands(config, services)?;
        add_open_api(config, services)?;
        web_token::add(config, services)?;
        let blocklist = config::array(config, "blocklist_token");
        if config::truthy(&blocklist, "enabled") {
            services.load("blocklist_token")?;
            services.container().set_alias(
                "lexik_jwt_authentication.blocklist_token.cache",
                config::string(config::get(&blocklist, "cache")),
            )?;
        } else {
            services
                .container()
                .get_definition(
                    "lexik_jwt_authentication.payload_enrichment.random_jti_enrichment",
                )?
                .clear_tag(pass::ENRICHMENT);
        }
        Ok(())
    }
}

/// The places of a token, and the answer after a sign-in.
fn add_sign_in(container: &ContainerBuilder, config: &PhpArray) -> Result<()> {
    let extractors = extractors::create(container, &config::array(config, "token_extractors"))?;
    container
        .get_definition("lexik_jwt_authentication.extractor.chain_extractor")?
        .replace_argument(0, extractors)?;
    if config::isset(config, "remove_token_from_body_when_cookies_used") {
        let remove = config::get(config, "remove_token_from_body_when_cookies_used").clone();
        container
            .get_definition(SUCCESS_HANDLER)?
            .replace_argument(3, remove)?;
    }
    Ok(())
}

/// The parameters, the encoder and the service that reads the keys.
fn add_keys(container: &mut ContainerBuilder, config: &PhpArray) -> Result<()> {
    for name in [
        "pass_phrase",
        "token_ttl",
        "clock_skew",
        "allow_no_expiration",
        "user_id_claim",
    ] {
        container.set_parameter(
            &format!("lexik_jwt_authentication.{name}"),
            config::get(config, name).clone(),
        )?;
    }
    let encoder = config::array(config, "encoder");
    container
        .set_alias(ENCODER, config::string(config::get(&encoder, "service")))?
        .set_public(true);
    container.set_alias(
        "Lexik\\Bundle\\JWTAuthenticationBundle\\Encoder\\JWTEncoderInterface",
        ENCODER,
    )?;
    container
        .set_alias(KEY_LOADER, "lexik_jwt_authentication.key_loader.raw")?
        .set_public(true);
    let loader = container.find_definition(KEY_LOADER)?;
    loader
        .replace_argument(0, config::get(config, "secret_key").clone())?
        .replace_argument(1, config::get(config, "public_key").clone())?;
    if config::isset(config, "additional_public_keys") {
        loader.replace_argument(3, config::get(config, "additional_public_keys").clone())?;
    }
    container.set_parameter(
        "lexik_jwt_authentication.encoder.signature_algorithm",
        config::get(&encoder, "signature_algorithm").clone(),
    )
}

fn add_commands(config: &PhpArray, services: &Services<'_>) -> Result<()> {
    services.load("console")?;
    let mut container = services.container();
    let encoder = config::array(config, "encoder");
    container
        .get_definition(KEYPAIR_COMMAND)?
        .replace_argument(1, config::get(config, "secret_key").clone())?
        .replace_argument(2, config::get(config, "public_key").clone())?
        .replace_argument(3, config::get(config, "pass_phrase").clone())?
        .replace_argument(4, config::get(&encoder, "signature_algorithm").clone())?;
    let debug = container.has_parameter("kernel.debug")
        && container.get_parameter("kernel.debug")?.is_truthy();
    if !debug {
        container.remove_definition("lexik_jwt_authentication.migrate_config_command");
    }
    Ok(())
}

/// The description of the sign-in in the API documentation.
fn add_open_api(config: &PhpArray, services: &Services<'_>) -> Result<()> {
    let api = config::array(config, "api_platform");
    if !config::truthy(&api, "enabled") {
        return Ok(());
    }
    if !services.has_bundle(API_PLATFORM)? {
        return Err(Error::logic(
            "API Platform cannot be detected. Try running \"composer require api-platform/core\".",
        ));
    }
    services.load("api_platform")?;
    services
        .container()
        .get_definition(OPEN_API)?
        .replace_argument(1, config::get(&api, "check_path").clone())?
        .replace_argument(2, config::get(&api, "username_path").clone())?
        .replace_argument(3, config::get(&api, "password_path").clone())?;
    Ok(())
}
