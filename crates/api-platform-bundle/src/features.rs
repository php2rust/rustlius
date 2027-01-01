//! The service files of each part of the API, and the parameters that
//! belong to them.
//!
//! Upstream: api-platform/symfony Bundle/DependencyInjection/ApiPlatformExtension.php

use package_bundle::Services;
use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::{Error, Result};

use crate::autoconfiguration::tag_interfaces;
use crate::formats::Formats;
use crate::is_key_name;
use crate::parameters::{at_path, copy};

const MANAGER_REGISTRY: &str = "Doctrine\\Persistence\\ManagerRegistry";
const SCOPING_CLIENT: &str = "Symfony\\Component\\HttpClient\\ScopingHttpClient";
const PURGER: &str = "api_platform.http_cache.purger";
const HTTP_CLIENT_TAG: &str = "api_platform.http_cache.http_client";

/// The option `enabled` of the section `name`.
fn is_enabled(options: &PhpArray, name: &str) -> bool {
    at_path(options, &[name, "enabled"]).is_truthy()
}

/// Loads each part, in the order of PHP.
pub fn load(services: &Services<'_>, options: &PhpArray, formats: &Formats) -> Result<()> {
    let uses_listeners = config::truthy(options, "use_symfony_listeners");
    set_oauth(services, options)?;
    load_open_api(services, options)?;
    load_swagger(services, options, uses_listeners)?;
    if config::isset(&formats.request, "jsonapi") {
        return Err(missing("JSON-API", "JSON-API", "api-platform/json-api"));
    }
    if config::isset(&formats.request, "jsonld") {
        let folder = if uses_listeners { "symfony" } else { "state" };
        services.load(&format!("{folder}/jsonld"))?;
        for file in ["state/hydra", "jsonld", "hydra"] {
            services.load(file)?;
        }
    }
    if ["jsonhal", "halforms"]
        .iter()
        .any(|format| config::isset(&formats.request, format))
    {
        return Err(missing("HAL", "HAL", "api-platform/hal"));
    }
    services.load("problem")?;
    set_graph_ql(services, options)?;
    {
        let mut container = services.container();
        if !container.get_parameter("kernel.debug")?.is_truthy() {
            container.remove_definition("api_platform.cache_warmer.cache_pool_clearer");
        }
    }
    load_doctrine(services, options)?;
    load_http_cache(services, options)?;
    load_validator(services, options, uses_listeners)?;
    if config::truthy(options, "enable_profiler") {
        services.load("data_collector")?;
        let debug = services.container().get_parameter("kernel.debug")?;
        if debug.is_truthy() {
            services.load("debug")?;
        }
    }
    if is_enabled(options, "mercure") {
        return Err(missing(
            "Mercure",
            "Symfony Mercure",
            "symfony/mercure-bundle",
        ));
    }
    if is_enabled(options, "messenger") {
        services.load("messenger")?;
    }
    copy(
        &mut services.container(),
        options,
        &[("elasticsearch.enabled", &["elasticsearch", "enabled"])],
    )?;
    if services.has_bundle("SecurityBundle")? {
        for file in ["security", "state/security", "state/security_validator"] {
            services.load(file)?;
        }
    }
    if is_enabled(options, "maker") {
        return Err(missing("Maker", "Maker", "symfony/maker-bundle"));
    }
    services.load("argument_resolver")?;
    services.load("link_security")?;
    if config::truthy(options, "enable_json_streamer") {
        return Err(Error::runtime("symfony/json-streamer is not installed."));
    }
    copy(
        &mut services.container(),
        options,
        &[
            ("mcp.format", &["mcp", "format"]),
            ("mcp.servers", &["mcp", "servers"]),
        ],
    )
}

/// The error for a part whose package is not there.
fn missing(feature: &str, component: &str, package: &str) -> Error {
    Error::logic(format!(
        "{feature} support cannot be enabled as the {component} component is not installed. Try running \"composer require {package}\"."
    ))
}

/// `registerOAuthConfiguration()`.
fn set_oauth(services: &Services<'_>, options: &PhpArray) -> Result<()> {
    copy(
        &mut services.container(),
        options,
        &[
            ("oauth.enabled", &["oauth", "enabled"]),
            ("oauth.clientId", &["oauth", "clientId"]),
            ("oauth.clientSecret", &["oauth", "clientSecret"]),
            ("oauth.type", &["oauth", "type"]),
            ("oauth.flow", &["oauth", "flow"]),
            ("oauth.tokenUrl", &["oauth", "tokenUrl"]),
            ("oauth.authorizationUrl", &["oauth", "authorizationUrl"]),
            ("oauth.refreshUrl", &["oauth", "refreshUrl"]),
            ("oauth.scopes", &["oauth", "scopes"]),
            ("oauth.pkce", &["oauth", "pkce"]),
        ],
    )
}

/// `registerOpenApiConfiguration()`.
fn load_open_api(services: &Services<'_>, options: &PhpArray) -> Result<()> {
    copy(
        &mut services.container(),
        options,
        &[
            ("openapi.termsOfService", &["openapi", "termsOfService"]),
            ("openapi.contact.name", &["openapi", "contact", "name"]),
            ("openapi.contact.url", &["openapi", "contact", "url"]),
            ("openapi.contact.email", &["openapi", "contact", "email"]),
            ("openapi.license.name", &["openapi", "license", "name"]),
            ("openapi.license.url", &["openapi", "license", "url"]),
            (
                "openapi.license.identifier",
                &["openapi", "license", "identifier"],
            ),
            (
                "openapi.overrideResponses",
                &["openapi", "overrideResponses"],
            ),
            ("openapi.tags", &["openapi", "tags"]),
            (
                "openapi.errorResourceClass",
                &["openapi", "error_resource_class"],
            ),
            (
                "openapi.validationErrorResourceClass",
                &["openapi", "validation_error_resource_class"],
            ),
        ],
    )?;
    services.load("json_schema")?;
    if at_path(options, &["json_schema", "generator"]).is_truthy() {
        return Err(Error::logic(
            "The \"api_platform.json_schema.generator\" option requires the Symfony JsonSchema component. Try running \"composer require symfony/json-schema\".",
        ));
    }
    Ok(())
}

/// `registerSwaggerConfiguration()`.
fn load_swagger(services: &Services<'_>, options: &PhpArray, uses_listeners: bool) -> Result<()> {
    const PAGES: [&str; 3] = ["enable_swagger_ui", "enable_re_doc", "enable_scalar"];
    let keys = at_path(options, &["swagger", "api_keys"]);
    for name in keys.as_array().into_iter().flat_map(PhpArray::keys) {
        let name = config::key(name);
        if !is_key_name(&name) {
            return Err(Error::runtime(format!(
                "The swagger api_keys key \"{name}\" is not valid, it should match \"^[a-zA-Z0-9._-]+$\""
            )));
        }
    }
    copy(
        &mut services.container(),
        options,
        &[("swagger.versions", &["swagger", "versions"])],
    )?;
    if !config::truthy(options, "enable_swagger") {
        if config::truthy(options, "enable_swagger_ui") {
            return Err(Error::runtime(
                "You can not enable the Swagger UI without enabling Swagger, fix this by enabling swagger via the configuration \"enable_swagger: true\".",
            ));
        }
        for page in PAGES {
            services
                .container()
                .set_parameter(&format!("api_platform.{page}"), false)?;
        }
        return Ok(());
    }
    services.load("openapi")?;
    services.load("openapi/yaml")?;
    if PAGES.iter().any(|page| config::truthy(options, page)) {
        services.load("swagger_ui")?;
        if uses_listeners {
            services.load("symfony/swagger_ui")?;
        }
        services.load("state/swagger_ui")?;
    } else {
        services
            .container()
            .remove_definition("api_platform.swagger.listener.ui");
    }
    let mut container = services.container();
    copy(
        &mut container,
        options,
        &[
            ("enable_swagger_ui", &["enable_swagger_ui"]),
            ("enable_re_doc", &["enable_re_doc"]),
            ("enable_scalar", &["enable_scalar"]),
            ("swagger.api_keys", &["swagger", "api_keys"]),
            (
                "swagger.persist_authorization",
                &["swagger", "persist_authorization"],
            ),
            ("swagger.with_credentials", &["swagger", "with_credentials"]),
            ("swagger.http_auth", &["swagger", "http_auth"]),
        ],
    )?;
    let configured = ["openapi", "swagger"]
        .map(|section| at_path(options, &[section, "swagger_ui_extra_configuration"]));
    let extra = match configured {
        [api, swagger] if api.is_truthy() && swagger.is_truthy() => {
            return Err(Error::runtime(
                "You can not set \"swagger_ui_extra_configuration\" twice - in \"openapi\" and \"swagger\" section.",
            ));
        }
        [api, _] if api.is_truthy() => api,
        [_, swagger] => swagger,
    };
    container.set_parameter("api_platform.swagger_ui.extra_configuration", extra.clone())?;
    copy(
        &mut container,
        options,
        &[(
            "scalar.extra_configuration",
            &["openapi", "scalar_extra_configuration"],
        )],
    )
}

/// `registerGraphQlConfiguration()`.
fn set_graph_ql(services: &Services<'_>, options: &PhpArray) -> Result<()> {
    if is_enabled(options, "graphql") {
        return Err(Error::runtime(
            "Graphql is enabled but not installed, run: composer require \"api-platform/graphql\".",
        ));
    }
    let mut container = services.container();
    container.set_parameter("api_platform.graphql.enabled", false)?;
    copy(
        &mut container,
        options,
        &[
            ("graphql.max_query_depth", &["graphql", "max_query_depth"]),
            (
                "graphql.max_query_complexity",
                &["graphql", "max_query_complexity"],
            ),
        ],
    )?;
    for name in ["introspection", "graphiql"] {
        container.set_parameter(&format!("api_platform.graphql.{name}.enabled"), false)?;
    }
    copy(
        &mut container,
        options,
        &[(
            "graphql.collection.pagination",
            &["graphql", "collection", "pagination"],
        )],
    )
}

/// `registerDoctrineOrmConfiguration()` and the one of the ODM.
fn load_doctrine(services: &Services<'_>, options: &PhpArray) -> Result<()> {
    if is_enabled(options, "doctrine") {
        {
            let mut container = services.container();
            if !container.has(MANAGER_REGISTRY) {
                container.set_alias(MANAGER_REGISTRY, "doctrine")?;
            }
            tag_interfaces(
                &mut container,
                &[
                    (
                        "ApiPlatform\\Doctrine\\Orm\\Extension\\QueryItemExtensionInterface",
                        "api_platform.doctrine.orm.query_extension.item",
                    ),
                    (
                        "ApiPlatform\\Doctrine\\Orm\\Extension\\QueryCollectionExtensionInterface",
                        "api_platform.doctrine.orm.query_extension.collection",
                    ),
                ],
            );
            container.register_for_autoconfiguration(
                "ApiPlatform\\Doctrine\\Orm\\Filter\\AbstractFilter",
            );
            tag_interfaces(
                &mut container,
                &[(
                    "ApiPlatform\\Doctrine\\Orm\\State\\LinksHandlerInterface",
                    "api_platform.doctrine.orm.links_handler",
                )],
            );
        }
        services.load("doctrine_orm")?;
        if !is_enabled(options, "eager_loading") {
            let mut container = services.container();
            for (class, id) in [
                ("EagerLoadingExtension", "eager_loading"),
                ("FilterEagerLoadingExtension", "filter_eager_loading"),
            ] {
                container.remove_alias(&format!("ApiPlatform\\Doctrine\\Orm\\Extension\\{class}"));
                container
                    .remove_definition(&format!("api_platform.doctrine.orm.query_extension.{id}"));
            }
        }
    }
    if is_enabled(options, "doctrine_mongodb_odm") {
        return Err(missing(
            "Doctrine MongoDB ODM",
            "doctrine ODM",
            "api-platform/doctrine-odm",
        ));
    }
    Ok(())
}

/// `registerHttpCacheConfiguration()`.
fn load_http_cache(services: &Services<'_>, options: &PhpArray) -> Result<()> {
    services.load("http_cache")?;
    services.load("http_cache_purger")?;
    let cache = config::array(options, "http_cache");
    let invalidation = config::array(&cache, "invalidation");
    if !config::truthy(&invalidation, "enabled") {
        return Ok(());
    }
    if is_enabled(options, "doctrine") {
        services.load("doctrine_orm_http_cache_purger")?;
    }
    services.load("state/http_cache_purger")?;
    let mut container = services.container();
    for client in config::array(&invalidation, "scoped_clients").values() {
        container
            .get_definition(&config::string(client))?
            .add_tag(HTTP_CLIENT_TAG, PhpArray::new());
    }
    let given = config::array(&invalidation, "request_options");
    for (key, url) in &config::array(&invalidation, "urls") {
        let mut request = php_array!["base_uri" => url.clone()];
        for (name, value) in &given {
            if !request.contains_key(name) {
                request.insert(name.clone(), value.clone());
            }
        }
        let client = Definition::new(
            Some(SCOPING_CLIENT),
            php_array![reference("http_client"), url.clone(), request],
        );
        client
            .set_factory(php_array![SCOPING_CLIENT, "forBaseUri"])
            .add_tag(HTTP_CLIENT_TAG, PhpArray::new());
        container.set_definition(
            &format!("api_platform.invalidation_http_client.{}", config::key(key)),
            client,
        )?;
    }
    if !container.has_definition(PURGER) {
        let purger = config::string(config::get(&invalidation, "purger"));
        container.set_alias(PURGER, purger.as_str())?;
    }
    Ok(())
}

/// `registerValidatorConfiguration()`.
fn load_validator(services: &Services<'_>, options: &PhpArray, uses_listeners: bool) -> Result<()> {
    let handling = if uses_listeners { "events" } else { "state" };
    services.load("metadata/validator")?;
    services.load("validator/validator")?;
    services.load(&format!("validator/{handling}"))?;
    let mut container = services.container();
    tag_interfaces(
        &mut container,
        &[
            (
                "ApiPlatform\\Symfony\\Validator\\ValidationGroupsGeneratorInterface",
                "api_platform.validation_groups_generator",
            ),
            (
                "ApiPlatform\\Symfony\\Validator\\Metadata\\Property\\Restriction\\PropertySchemaRestrictionMetadataInterface",
                "api_platform.metadata.property_schema_restriction",
            ),
        ],
    );
    container.set_parameter(
        "api_platform.validator.serialize_payload_fields",
        at_path(options, &["validator", "serialize_payload_fields"]).clone(),
    )
}
