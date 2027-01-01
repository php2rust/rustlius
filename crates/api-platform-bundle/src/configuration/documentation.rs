//! The options of the documentation: OAuth, Swagger and `OpenAPI`.
//!
//! Upstream: api-platform/symfony Bundle/DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::Error;
use symfony_config::definition::builder::NodeBuilder;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_dependency_injection::bundle_support::config;

use super::{any_array, flag, scalar};
use crate::is_key_name;

/// The supported version of `OpenAPI`.
const VERSION: i64 = 3;
const UI_INFO: &str = "To pass extra configuration to Swagger UI, like docExpansion or filter.";
const KEY_MESSAGE: &str = "The api keys \"key\" is not valid according to the pattern enforced by OpenAPI 3.1 ^[a-zA-Z0-9._-]+$.";

/// `addOAuthSection()`.
pub fn add_oauth<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let oauth = options
        .array_node("oauth", None)?
        .can_be_enabled(None)?
        .add_defaults_if_not_set()
        .children();
    scalar(&oauth, "clientId", "", "The oauth client id.")?;
    scalar(
        &oauth,
        "clientSecret",
        "",
        "The OAuth client secret. Never use this parameter in your production environment. It exposes crucial security information. This feature is intended for dev/test environments only. Enable \"oauth.pkce\" instead",
    )?;
    flag(&oauth, "pkce", false, "Enable the oauth PKCE.")?;
    for (name, default, info) in [
        ("type", "oauth2", "The oauth type."),
        ("flow", "application", "The oauth flow grant type."),
        ("tokenUrl", "", "The oauth token url."),
        ("authorizationUrl", "", "The oauth authentication url."),
        ("refreshUrl", "", "The oauth refresh url."),
    ] {
        scalar(&oauth, name, default, info)?;
    }
    oauth
        .array_node("scopes", None)?
        .normalize_keys(false)
        .scalar_prototype()?;
    Ok(())
}

/// `addSwaggerSection()`.
pub fn add_swagger<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let swagger = options
        .array_node("swagger", None)?
        .add_defaults_if_not_set()
        .children();
    flag(
        &swagger,
        "persist_authorization",
        false,
        "Persist the SwaggerUI Authorization in the localStorage.",
    )?;
    flag(
        &swagger,
        "with_credentials",
        false,
        "Send credentials (cookies, authorization headers) on Swagger UI cross-origin requests (e.g. when running behind Cloudflare Access).",
    )?;
    add_versions(&swagger)?;
    let keys = swagger
        .array_node("api_keys", None)?
        .use_attribute_as_key("key", true);
    keys.validate()
        .if_true_with(has_invalid_name)
        .then_invalid(KEY_MESSAGE)
        .end()?;
    let key = keys.array_prototype()?.children();
    key.scalar_node("name")?
        .info("The name of the header or query parameter containing the api key.");
    key.enum_node("type")?
        .info("Whether the api key should be a query parameter or a header.")
        .values(vec![Value::from("query"), Value::from("header")])?;
    let schemes = swagger
        .array_node("http_auth", None)?
        .info("Creates http security schemes for OpenAPI.")
        .use_attribute_as_key("key", true);
    schemes
        .validate()
        .if_true_with(has_invalid_name)
        .then_invalid(KEY_MESSAGE)
        .end()?;
    let scheme = schemes.array_prototype()?.children();
    scheme
        .scalar_node("scheme")?
        .info("The OpenAPI HTTP auth scheme, for example \"bearer\"");
    scheme
        .scalar_node("bearerFormat")?
        .info("The OpenAPI HTTP bearer format");
    any_array(&swagger, "swagger_ui_extra_configuration", UI_INFO)
}

fn add_versions<P: BuilderParent>(swagger: &NodeBuilder<P>) -> Result<(), Error> {
    let versions = swagger
        .array_node("versions", None)?
        .info("The active versions of OpenAPI to be exported or used in Swagger UI. The first value is the default.")
        .default_value(php_array![VERSION])?;
    versions
        .before_normalization()
        .always_then(|versions| {
            let versions = versions
                .as_array()
                .cloned()
                .unwrap_or_else(|| PhpArray::list([versions]));
            let mut numbers = PhpArray::new();
            for (key, version) in &versions {
                numbers.insert(key.clone(), Value::Int(to_int(version)));
            }
            Ok(Value::Array(numbers))
        })
        .end()?;
    versions
        .validate()
        .if_true_with(|versions| {
            let mut versions = versions.as_array().into_iter().flat_map(PhpArray::values);
            versions.any(|version| to_int(version) != VERSION)
        })
        .then_invalid(format!(
            "Only the versions {VERSION} are supported. Got %s."
        ))
        .end()?;
    versions.scalar_prototype()?;
    Ok(())
}

/// A name that `OpenAPI` does not permit.
fn has_invalid_name(keys: &Value) -> bool {
    let mut names = keys.as_array().into_iter().flat_map(PhpArray::keys);
    names.any(|name| !is_key_name(&config::key(name)))
}

/// `addOpenApiSection()`.
pub fn add_open_api<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let api = options
        .array_node("openapi", None)?
        .add_defaults_if_not_set()
        .children();
    let contact = api
        .array_node("contact", None)?
        .add_defaults_if_not_set()
        .children();
    for (name, info) in [
        (
            "name",
            "The identifying name of the contact person/organization.",
        ),
        (
            "url",
            "The URL pointing to the contact information. MUST be in the format of a URL.",
        ),
        (
            "email",
            "The email address of the contact person/organization. MUST be in the format of an email address.",
        ),
    ] {
        scalar(&contact, name, Value::Null, info)?;
    }
    scalar(
        &api,
        "termsOfService",
        Value::Null,
        "A URL to the Terms of Service for the API. MUST be in the format of a URL.",
    )?;
    let tag = api
        .array_node("tags", None)?
        .info("Global OpenApi tags overriding the default computed tags if specified.")
        .array_prototype()?
        .children();
    tag.scalar_node("name")?.is_required()?;
    tag.scalar_node("description")?.default_null()?;
    let license = api
        .array_node("license", None)?
        .add_defaults_if_not_set()
        .children();
    for (name, info) in [
        ("name", "The license name used for the API."),
        (
            "url",
            "URL to the license used for the API. MUST be in the format of a URL.",
        ),
        (
            "identifier",
            "An SPDX license expression for the API. The identifier field is mutually exclusive of the url field.",
        ),
    ] {
        scalar(&license, name, Value::Null, info)?;
    }
    any_array(&api, "swagger_ui_extra_configuration", UI_INFO)?;
    any_array(
        &api,
        "scalar_extra_configuration",
        "To pass extra configuration to Scalar API Reference, like theme or darkMode.",
    )?;
    flag(
        &api,
        "overrideResponses",
        true,
        "Whether API Platform adds automatic responses to the OpenAPI documentation.",
    )?;
    scalar(
        &api,
        "error_resource_class",
        Value::Null,
        "The class used to represent errors in the OpenAPI documentation.",
    )?;
    scalar(
        &api,
        "validation_error_resource_class",
        Value::Null,
        "The class used to represent validation errors in the OpenAPI documentation.",
    )
}
