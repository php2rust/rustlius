//! The options of the parts that an application can have: JSON:API,
//! GraphQL, the HTTP cache, Mercure, Elasticsearch, the maker, MCP; and
//! the HTTP status of the exceptions.
//!
//! Upstream: api-platform/symfony Bundle/DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::Error;
use symfony_config::definition::builder::NodeBuilder;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_dependency_injection::bundle_support::config;

use super::{any_array, flag, invalid, scalar};

/// The options `jsonapi`.
pub fn add_json_api<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let json_api = options
        .array_node("jsonapi", None)?
        .add_defaults_if_not_set()
        .children();
    for (name, info) in [
        (
            "use_iri_as_id",
            "Set to true to use IRIs instead of entity identifiers as the \"id\" field in JSON:API responses. Defaults to false, which uses the entity identifier and exposes the IRI as \"links.self\".",
        ),
        (
            "allow_client_generated_id",
            "Allow client-generated IDs on JSON:API POST per https://jsonapi.org/format/#crud-creating-client-ids. Off by default to prevent id spoofing on public endpoints.",
        ),
        (
            "strict_resource_type",
            "Require the \"type\" member of JSON:API request resource objects (400 when missing) and reject a \"type\" that does not match the endpoint resource on POST, PUT and PATCH (409 Conflict), per https://jsonapi.org/format/#crud-creating-responses-409.",
        ),
        (
            "strict_member_names",
            "Expose the \"id\" and \"type\" properties as \"resourceId\" and \"resourceType\" attributes instead of \"_id\" and \"_type\", which are not valid member names per https://jsonapi.org/format/#document-member-names. The \"links\", \"relationships\" and \"included\" properties are no longer renamed.",
        ),
    ] {
        flag(&json_api, name, false, info)?;
    }
    Ok(())
}

/// `addGraphQlSection()`.
pub fn add_graph_ql<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let graph_ql = options
        .array_node("graphql", None)?
        .can_be_enabled(None)?
        .add_defaults_if_not_set()
        .children();
    graph_ql
        .scalar_node("default_ide")?
        .default_value("graphiql")?;
    graph_ql
        .array_node("graphiql", None)?
        .can_be_enabled(None)?;
    graph_ql
        .array_node("introspection", None)?
        .can_be_disabled(None)?;
    graph_ql
        .integer_node("max_query_depth")?
        .default_value(20)?;
    graph_ql
        .integer_node("max_query_complexity")?
        .default_value(500)?;
    scalar(
        &graph_ql,
        "nesting_separator",
        "_",
        "The separator to use to filter nested fields.",
    )?;
    graph_ql
        .array_node("collection", None)?
        .add_defaults_if_not_set()
        .children()
        .array_node("pagination", None)?
        .can_be_disabled(None)?;
    Ok(())
}

/// `addHttpCacheSection()`.
pub fn add_http_cache<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let cache = options
        .array_node("http_cache", None)?
        .add_defaults_if_not_set()
        .children();
    cache
        .boolean_node("public")?
        .default_null()?
        .info("To make all responses public by default.");
    let invalidation = cache
        .array_node("invalidation", None)?
        .info("Enable the tags-based cache invalidation system.")
        .can_be_enabled(None)?
        .children();
    for (name, info) in [
        (
            "urls",
            "URLs of the Varnish servers to purge using cache tags when a resource is updated.",
        ),
        (
            "scoped_clients",
            "Service names of scoped client to use by the cache purger.",
        ),
    ] {
        invalidation
            .array_node(name, None)?
            .default_value(PhpArray::new())?
            .info(info)
            .scalar_prototype()?;
    }
    invalidation
        .integer_node("max_header_length")?
        .default_value(7500)?
        .info("Max header length supported by the cache server.");
    any_array(
        &invalidation,
        "request_options",
        "To pass options to the client charged with the request.",
    )?;
    scalar(
        &invalidation,
        "purger",
        "api_platform.http_cache.purger.varnish",
        "Specify a purger to use (available values: \"api_platform.http_cache.purger.varnish.ban\", \"api_platform.http_cache.purger.varnish.xkey\", \"api_platform.http_cache.purger.souin\").",
    )
}

/// `addMercureSection()`.
pub fn add_mercure<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let mercure = options
        .array_node("mercure", None)?
        .can_be_enabled(None)?
        .children();
    scalar(
        &mercure,
        "hub_url",
        Value::Null,
        "The URL sent in the Link HTTP header. If not set, will default to the URL for MercureBundle's default hub.",
    )?;
    flag(
        &mercure,
        "include_type",
        false,
        "Always include @type in updates (including delete ones).",
    )?;
    flag(
        &mercure,
        "resolve_resource_objects",
        false,
        "Publish one update per resource exposing the persisted object (e.g. resources using stateOptions), resolved by api_platform.state.resource_object_resolver.",
    )
}

/// `addElasticsearchSection()`.
pub fn add_elasticsearch<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let search = options
        .array_node("elasticsearch", None)?
        .can_be_enabled(None)?
        .add_defaults_if_not_set();
    search
        .validate()
        .if_true_with(|options| {
            !config::at(options, "ssl_ca_bundle").is_null()
                && matches!(config::at(options, "ssl_verification"), Value::Bool(false))
        })
        .then_invalid("The \"ssl_ca_bundle\" and \"ssl_verification: false\" options cannot be used together. Either provide a CA bundle path or disable SSL verification, not both.")
        .end()?;
    let options = search.children();
    options
        .boolean_node("enabled")?
        .default_false()?
        .validate()
        .if_true()
        .then(|_| {
            Err(invalid("The elasticsearch/elasticsearch or opensearch-project/opensearch-php package is required for Elasticsearch support."))
        })
        .end()?;
    let hosts = options.array_node("hosts", None)?;
    hosts.before_normalization().cast_to_array().end()?;
    hosts.default_value(PhpArray::new())?.scalar_prototype()?;
    scalar(
        &options,
        "ssl_ca_bundle",
        Value::Null,
        "Path to the SSL CA bundle file for Elasticsearch SSL verification.",
    )?;
    flag(
        &options,
        "ssl_verification",
        true,
        "Enable or disable SSL verification for Elasticsearch connections.",
    )?;
    options
        .enum_node("client")?
        .values(vec![Value::from("elasticsearch"), Value::from("opensearch")])?
        .default_value("elasticsearch")?
        .info("The search engine client to use: \"elasticsearch\" or \"opensearch\".")
        .validate()
        .if_true_with(|client| config::string(client) == "opensearch")
        .then(|_| {
            Err(invalid("Setting api_platform.elasticsearch.client to \"opensearch\" requires the opensearch-project/opensearch-php package. Try running \"composer require opensearch-project/opensearch-php\"."))
        })
        .end()?;
    Ok(())
}

/// `addMakerSection()`.
pub fn add_maker<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let maker = options
        .array_node("maker", None)?
        .can_be_enabled(None)?
        .children();
    scalar(
        &maker,
        "namespace_prefix",
        "",
        "Add a prefix to all maker generated classes. e.g set it to \"Api\" to set the maker namespace to \"App\\Api\\\" (if the maker.root_namespace config is App). e.g. App\\Api\\State\\MyStateProcessor",
    )
}

/// `addMcpSection()`.
pub fn add_mcp<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let mcp = options
        .array_node("mcp", None)?
        .can_be_disabled(None)?
        .children();
    scalar(
        &mcp,
        "format",
        "jsonld",
        "The serialization format used for MCP tool input/output. Must be a format registered in api_platform.formats (e.g. \"jsonld\", \"json\", \"jsonapi\").",
    )?;
    mcp.array_node("servers", None)?
        .info("The symfony/mcp-bundle servers (mcp.servers.<name>) API Platform registers its MCP tools and resources on. Empty means every server.")
        .default_value(PhpArray::new())?
        .scalar_prototype()?;
    Ok(())
}

/// `addExceptionToStatusSection()`.
pub fn add_exception_to_status<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let exceptions = options
        .array_node("exception_to_status", None)?
        .default_value(php_array![
            "Symfony\\Component\\Serializer\\Exception\\ExceptionInterface" => 400,
            "ApiPlatform\\Metadata\\Exception\\InvalidArgumentException" => 400,
            "Doctrine\\ORM\\OptimisticLockException" => 409,
            "Doctrine\\DBAL\\Exception\\UniqueConstraintViolationException" => 422,
            "Doctrine\\DBAL\\Exception\\ForeignKeyConstraintViolationException" => 409,
        ])?
        .info("The list of exceptions mapped to their HTTP status code.")
        .normalize_keys(false)
        .use_attribute_as_key("exception_class", true);
    exceptions.integer_prototype()?;
    exceptions
        .validate()
        .if_array()
        .then(|exceptions| {
            for status in exceptions.as_array().into_iter().flat_map(PhpArray::values) {
                let status = to_int(status);
                if !(100..600).contains(&status) {
                    return Err(invalid(format!(
                        "The HTTP status code \"{status}\" is not valid."
                    )));
                }
            }
            Ok(exceptions)
        })
        .end()?;
    Ok(())
}
