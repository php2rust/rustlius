//! The configuration `api_platform`.
//!
//! The parts of API Platform that are not in this port are not enabled by
//! default, as in PHP when their package is not installed.
//!
//! Upstream: api-platform/symfony Bundle/DependencyInjection/Configuration.php

mod defaults;
mod documentation;
mod features;

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{NodeBuilder, TreeBuilder};
use symfony_config::{Class, Error};
use symfony_dependency_injection::bundle_support::config;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("api_platform")?;
    let root = tree.get_root_node();
    root.before_normalization()
        .if_true_with(|options| matches!(config::at(options, "enable_swagger"), Value::Bool(false)))
        .then(disable_versions)
        .end()?;
    let options = root.children();
    add_general(&options)?;
    add_switches(&options)?;
    add_collection(&options)?;
    let mapping = options
        .array_node("mapping", None)?
        .add_defaults_if_not_set()
        .children();
    mapping.array_node("imports", None)?.scalar_prototype()?;
    mapping.array_node("paths", None)?.scalar_prototype()?;
    let serializer = options
        .array_node("serializer", None)?
        .add_defaults_if_not_set()
        .children();
    flag(
        &serializer,
        "hydra_prefix",
        false,
        "Use the \"hydra:\" prefix.",
    )?;
    flag(
        &serializer,
        "discriminator_map",
        false,
        "Expose the subtypes declared in the serializer discriminator map of a resource (polymorphic resources): subtype properties are readable, writable and documented.",
    )?;
    options
        .array_node("doctrine", None)?
        .can_be_disabled(None)?;
    options
        .array_node("doctrine_mongodb_odm", None)?
        .can_be_enabled(None)?;
    documentation::add_oauth(&options)?;
    features::add_graph_ql(&options)?;
    documentation::add_swagger(&options)?;
    features::add_http_cache(&options)?;
    features::add_mercure(&options)?;
    options
        .array_node("messenger", None)?
        .can_be_disabled(None)?;
    features::add_elasticsearch(&options)?;
    documentation::add_open_api(&options)?;
    features::add_maker(&options)?;
    features::add_mcp(&options)?;
    features::add_exception_to_status(&options)?;
    add_formats(&options)?;
    options
        .array_node("jsonschema_formats", None)?
        .default_value(PhpArray::new())?
        .info("The JSON formats to compute the JSON Schemas for.")
        .scalar_prototype()?;
    let schema = options
        .array_node("json_schema", None)?
        .add_defaults_if_not_set()
        .children();
    flag(
        &schema,
        "generator",
        false,
        "Build JSON Schemas with the Symfony JsonSchema component (experimental, requires symfony/json-schema).",
    )?;
    defaults::add(&options)?;
    Ok(tree)
}

/// A program without Swagger has no versions of it.
#[expect(
    clippy::needless_pass_by_value,
    clippy::unnecessary_wraps,
    reason = "the signature of the callback"
)]
fn disable_versions(value: Value) -> Result<Value, Error> {
    let mut options = value.as_array().cloned().unwrap_or_default();
    let mut swagger = config::array(&options, "swagger");
    swagger.insert("versions", Value::Array(PhpArray::new()));
    options.insert("swagger", Value::Array(swagger));
    Ok(Value::Array(options))
}

/// `new InvalidConfigurationException($message)`.
fn invalid(message: impl Into<String>) -> Error {
    Error::new(Class::InvalidConfiguration, message.into())
}

/// A boolean option.
fn flag<P: BuilderParent>(
    options: &NodeBuilder<P>,
    name: &str,
    default: bool,
    info: &str,
) -> Result<(), Error> {
    options
        .boolean_node(name)?
        .default_value(default)?
        .info(info);
    Ok(())
}

/// An option with one value.
fn scalar<P: BuilderParent>(
    options: &NodeBuilder<P>,
    name: &str,
    default: impl Into<Value>,
    info: &str,
) -> Result<(), Error> {
    options
        .scalar_node(name)?
        .default_value(default.into())?
        .info(info);
    Ok(())
}

/// An option with one value that is not empty.
fn filled<P: BuilderParent>(
    options: &NodeBuilder<P>,
    name: &str,
    default: &str,
    info: &str,
) -> Result<(), Error> {
    options
        .scalar_node(name)?
        .cannot_be_empty()?
        .default_value(default)?
        .info(info);
    Ok(())
}

/// An option that must be an array with any content.
fn any_array<P: BuilderParent>(
    options: &NodeBuilder<P>,
    name: &str,
    info: &str,
) -> Result<(), Error> {
    options
        .variable_node(name)?
        .default_value(PhpArray::new())?
        .info(info)
        .validate()
        .if_true_with(|value| value.as_array().is_none())
        .then_invalid(format!("The {name} parameter must be an array."))
        .end()?;
    Ok(())
}

fn add_general<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    filled(options, "title", "", "The title of the API.")?;
    filled(options, "description", "", "The description of the API.")?;
    filled(options, "version", "0.0.0", "The version of the API.")?;
    flag(
        options,
        "show_webby",
        true,
        "If true, show Webby on the documentation page",
    )?;
    flag(
        options,
        "use_symfony_listeners",
        false,
        "Uses Symfony event listeners instead of the ApiPlatform\\Symfony\\Controller\\MainController.",
    )?;
    scalar(
        options,
        "name_converter",
        Value::Null,
        "Specify a name converter to use.",
    )?;
    scalar(
        options,
        "asset_package",
        Value::Null,
        "Specify an asset package name to use.",
    )?;
    scalar(
        options,
        "path_segment_name_generator",
        "api_platform.metadata.path_segment_name_generator.underscore",
        "Specify a path name generator to use.",
    )?;
    scalar(
        options,
        "inflector",
        "api_platform.metadata.inflector",
        "Specify an inflector to use.",
    )?;
    options
        .array_node("validator", None)?
        .add_defaults_if_not_set()
        .children()
        .variable_node("serialize_payload_fields")?
        .default_value(PhpArray::new())?
        .info("Set to null to serialize all payload fields when a validation error is thrown, or set the fields you want to include explicitly.");
    features::add_json_api(options)?;
    add_eager_loading(options)
}

fn add_eager_loading<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let loading = options
        .array_node("eager_loading", None)?
        .can_be_disabled(None)?
        .add_defaults_if_not_set()
        .children();
    flag(
        &loading,
        "fetch_partial",
        false,
        "Fetch only partial data according to serialization groups. If enabled, Doctrine ORM entities will not work as expected if any of the other fields are used.",
    )?;
    loading
        .integer_node("max_joins")?
        .default_value(30)?
        .info("Max number of joined relations before EagerLoading throws a RuntimeException");
    flag(
        &loading,
        "force_eager",
        true,
        "Force join on every relation. If disabled, it will only join relations having the EAGER fetch mode.",
    )?;
    flag(
        &loading,
        "honor_fetch_eager",
        false,
        "Join relations marked with \"fetchEager: true\" even when \"force_eager\" is disabled. Only applies to to-one relations.",
    )
}

/// The options that are on or off.
const SWITCHES: [(&str, bool, &str); 11] = [
    (
        "handle_symfony_errors",
        false,
        "Allows to handle symfony exceptions.",
    ),
    (
        "enable_swagger",
        true,
        "Enable the Swagger documentation and export.",
    ),
    ("enable_json_streamer", false, "Enable json streamer."),
    ("enable_swagger_ui", true, "Enable Swagger UI"),
    ("enable_re_doc", true, "Enable ReDoc"),
    ("enable_scalar", true, "Enable Scalar API Reference"),
    ("enable_entrypoint", true, "Enable the entrypoint"),
    ("enable_docs", true, "Enable the docs"),
    (
        "enable_head_request_optimization",
        true,
        "Skip response body construction on HEAD requests so collections are not iterated. Disable to process HEAD identically to GET.",
    ),
    (
        "enable_profiler",
        true,
        "Enable the data collector and the WebProfilerBundle integration.",
    ),
    (
        "enable_phpdoc_parser",
        true,
        "Enable resource metadata collector using PHPStan PhpDocParser.",
    ),
];

fn add_switches<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    SWITCHES
        .iter()
        .try_for_each(|(name, default, info)| flag(options, name, *default, info))
}

/// `OrderFilterInterface::NULLS_DIRECTION_MAP`, without the directions.
const NULLS: [&str; 4] = [
    "nulls_smallest",
    "nulls_largest",
    "nulls_always_first",
    "nulls_always_last",
];

fn add_collection<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let collection = options
        .array_node("collection", None)?
        .add_defaults_if_not_set()
        .children();
    filled(
        &collection,
        "exists_parameter_name",
        "exists",
        "The name of the query parameter to filter on nullable field values.",
    )?;
    scalar(&collection, "order", "ASC", "The default order of results.")?;
    filled(
        &collection,
        "order_parameter_name",
        "order",
        "The name of the query parameter to order results.",
    )?;
    let comparisons = NULLS.map(Value::from).into_iter().chain([Value::Null]);
    collection
        .enum_node("order_nulls_comparison")?
        .default_null()?
        .values(comparisons.collect())?
        .info("The nulls comparison strategy.");
    let pagination = collection
        .array_node("pagination", None)?
        .can_be_disabled(None)?
        .add_defaults_if_not_set()
        .children();
    for (name, default, info) in [
        (
            "page_parameter_name",
            "page",
            "The default name of the parameter handling the page number.",
        ),
        (
            "enabled_parameter_name",
            "pagination",
            "The name of the query parameter to enable or disable pagination.",
        ),
        (
            "items_per_page_parameter_name",
            "itemsPerPage",
            "The name of the query parameter to set the number of items per page.",
        ),
        (
            "partial_parameter_name",
            "partial",
            "The name of the query parameter to enable or disable partial pagination.",
        ),
    ] {
        filled(&pagination, name, default, info)?;
    }
    Ok(())
}

fn add_formats<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let types = |types: PhpArray| php_array!["mime_types" => types];
    let linked_data = || types(php_array!["application/ld+json"]);
    for (name, default) in [
        ("formats", php_array!["jsonld" => linked_data()]),
        (
            "patch_formats",
            php_array!["json" => types(php_array!["application/merge-patch+json"])],
        ),
        (
            "docs_formats",
            php_array![
                "jsonld" => linked_data(),
                "jsonopenapi" => types(php_array!["application/vnd.openapi+json"]),
                "html" => types(php_array!["text/html"]),
                "yamlopenapi" => types(php_array!["application/vnd.openapi+yaml"]),
            ],
        ),
        (
            "error_formats",
            php_array![
                "jsonld" => linked_data(),
                "jsonproblem" => types(php_array!["application/problem+json"]),
                "json" => types(php_array!["application/problem+json", "application/json"]),
            ],
        ),
    ] {
        let format = options
            .array_node(name, None)?
            .default_value(default)?
            .info("The list of enabled formats. The first one will be the default.")
            .normalize_keys(false)
            .use_attribute_as_key("format", true);
        format
            .before_normalization()
            .if_array()
            .then(add_mime_types)
            .end()?;
        format
            .array_prototype()?
            .children()
            .array_node("mime_types", None)?
            .scalar_prototype()?;
    }
    Ok(())
}

/// A format can be written as the list of its MIME types.
#[expect(
    clippy::needless_pass_by_value,
    clippy::unnecessary_wraps,
    reason = "the signature of the callback"
)]
fn add_mime_types(formats: Value) -> Result<Value, Error> {
    let mut complete = PhpArray::new();
    for (format, value) in formats.as_array().into_iter().flat_map(PhpArray::iter) {
        let value = if config::at(value, "mime_types").is_null() {
            Value::from(php_array!["mime_types" => value.clone()])
        } else {
            value.clone()
        };
        complete.insert(format.clone(), value);
    }
    Ok(Value::Array(complete))
}
