//! The parameters of the container that hold the configuration.
//!
//! Upstream: api-platform/symfony Bundle/DependencyInjection/ApiPlatformExtension.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::formats::Formats;
use crate::names::RESOURCE;

/// `UrlGeneratorInterface::ABS_PATH`.
const ABSOLUTE_PATH: i64 = 1;
/// The default number of items of a page, and its maximum.
const ITEMS_PER_PAGE: i64 = 30;
/// The default that hides a resource in the documentation.
pub const HIDE_HYDRA: &str = "hideHydraOperation";
/// The default context of the serializer.
pub const SERIALIZER_CONTEXT: &str = "serializer.default_context";

/// The value at `path`; `null` when a part of it does not exist.
pub fn at_path<'a>(options: &'a PhpArray, path: &[&str]) -> &'a Value {
    let Some((first, rest)) = path.split_first() else {
        return &Value::Null;
    };
    let first = config::get(options, first);
    rest.iter()
        .fold(first, |value, name| config::at(value, name))
}

/// `$value ?? $default`.
fn or(value: &Value, default: impl Into<Value>) -> Value {
    if value.is_null() {
        default.into()
    } else {
        value.clone()
    }
}

/// Sets `api_platform.$name` to the value at the path for each name.
pub fn copy(
    container: &mut ContainerBuilder,
    options: &PhpArray,
    names: &[(&str, &[&str])],
) -> Result<()> {
    for (name, path) in names {
        container.set_parameter(
            &format!("api_platform.{name}"),
            at_path(options, path).clone(),
        )?;
    }
    Ok(())
}

/// The context of the serializer, with the prefix of Hydra.
pub fn set_context(container: &mut ContainerBuilder, options: &PhpArray) -> Result<()> {
    let prefix = at_path(options, &["serializer", "hydra_prefix"]).clone();
    let mut context = php_array!["hydra_prefix" => prefix];
    if container.has_parameter(SERIALIZER_CONTEXT) {
        let given = container.get_parameter(SERIALIZER_CONTEXT)?;
        for (name, value) in given.as_array().into_iter().flat_map(PhpArray::iter) {
            if !context.contains_key(name) {
                context.insert(name.clone(), value.clone());
            }
        }
    }
    container.set_parameter("api_platform.serializer.default_context", context.clone())?;
    if !container.has_parameter(SERIALIZER_CONTEXT) {
        container.set_parameter(SERIALIZER_CONTEXT, context)?;
    }
    Ok(())
}

/// The parameters of `registerCommonConfiguration()`.
pub fn set_common(
    container: &mut ContainerBuilder,
    options: &PhpArray,
    formats: &Formats,
) -> Result<()> {
    copy(
        container,
        options,
        &[
            ("enable_entrypoint", &["enable_entrypoint"]),
            ("enable_docs", &["enable_docs"]),
            (
                "enable_head_request_optimization",
                &["enable_head_request_optimization"],
            ),
            ("title", &["title"]),
            ("description", &["description"]),
            ("version", &["version"]),
            ("show_webby", &["show_webby"]),
        ],
    )?;
    let defaults = config::array(options, "defaults");
    container.set_parameter(
        "api_platform.url_generation_strategy",
        or(
            config::get(&defaults, "url_generation_strategy"),
            ABSOLUTE_PATH,
        ),
    )?;
    copy(
        container,
        options,
        &[("exception_to_status", &["exception_to_status"])],
    )?;
    for (name, formats) in [
        ("formats", formats.formats.clone()),
        ("patch_formats", formats.patch.clone()),
        ("error_formats", formats.errors.clone()),
        ("docs_formats", formats.docs.clone()),
        ("entrypoint_formats", formats.entry_point()),
        // PHP does not write the formats that it found here.
        ("jsonschema_formats", PhpArray::new()),
    ] {
        container.set_parameter(&format!("api_platform.{name}"), formats)?;
    }
    copy(
        container,
        options,
        &[
            ("eager_loading.enabled", &["eager_loading", "enabled"]),
            ("eager_loading.max_joins", &["eager_loading", "max_joins"]),
            (
                "eager_loading.fetch_partial",
                &["eager_loading", "fetch_partial"],
            ),
            (
                "eager_loading.force_eager",
                &["eager_loading", "force_eager"],
            ),
            (
                "eager_loading.honor_fetch_eager",
                &["eager_loading", "honor_fetch_eager"],
            ),
            (
                "collection.exists_parameter_name",
                &["collection", "exists_parameter_name"],
            ),
            ("collection.order", &["collection", "order"]),
            (
                "collection.order_parameter_name",
                &["collection", "order_parameter_name"],
            ),
            (
                "collection.order_nulls_comparison",
                &["collection", "order_nulls_comparison"],
            ),
        ],
    )?;
    set_pagination(container, options, &defaults)?;
    container.set_parameter(
        "api_platform.handle_symfony_errors",
        config::get(options, "handle_symfony_errors").clone(),
    )?;
    set_http_cache(container, options)
}

fn set_pagination(
    container: &mut ContainerBuilder,
    options: &PhpArray,
    defaults: &PhpArray,
) -> Result<()> {
    let names = at_path(options, &["collection", "pagination"]);
    let names = names.as_array().cloned().unwrap_or_default();
    let maximum = if defaults.contains_key(&"pagination_maximum_items_per_page".into()) {
        config::get(defaults, "pagination_maximum_items_per_page").clone()
    } else {
        Value::Int(ITEMS_PER_PAGE)
    };
    let given = |name: &str, default: Value| {
        or(
            config::get(defaults, &format!("pagination_{name}")),
            default,
        )
    };
    let mut values: Vec<(&str, Value)> = vec![
        ("enabled", given("enabled", Value::Bool(true))),
        ("partial", given("partial", Value::Bool(false))),
        (
            "client_enabled",
            given("client_enabled", Value::Bool(false)),
        ),
        (
            "client_items_per_page",
            given("client_items_per_page", Value::Bool(false)),
        ),
        (
            "client_partial",
            given("client_partial", Value::Bool(false)),
        ),
        (
            "items_per_page",
            given("items_per_page", Value::Int(ITEMS_PER_PAGE)),
        ),
        ("maximum_items_per_page", maximum),
    ];
    for name in [
        "page_parameter_name",
        "enabled_parameter_name",
        "items_per_page_parameter_name",
        "partial_parameter_name",
    ] {
        values.push((name, given(name, config::get(&names, name).clone())));
    }
    for (name, value) in values {
        container.set_parameter(&format!("api_platform.collection.pagination.{name}"), value)?;
    }
    let mut pagination = names;
    for (name, value) in defaults {
        let name = config::key(name);
        if name.starts_with("pagination_") {
            let name = name.replace("pagination_", "");
            pagination.insert(name.as_str(), value.clone());
        }
    }
    container.set_parameter("api_platform.collection.pagination", pagination)
}

fn set_http_cache(container: &mut ContainerBuilder, options: &PhpArray) -> Result<()> {
    let header = |path: &[&str], default: Value| {
        let path = [&["defaults", "cache_headers"], path].concat();
        or(at_path(options, &path), default)
    };
    let setting = |path: &[&str]| at_path(options, path).clone();
    for (name, value) in [
        ("etag", header(&["etag"], Value::Bool(true))),
        ("max_age", header(&["max_age"], Value::Null)),
        ("shared_max_age", header(&["shared_max_age"], Value::Null)),
        ("vary", header(&["vary"], Value::from(php_array!["Accept"]))),
        (
            "public",
            header(&["public"], setting(&["http_cache", "public"])),
        ),
        (
            "stale_while_revalidate",
            header(&["stale_while_revalidate"], Value::Null),
        ),
        ("stale_if_error", header(&["stale_if_error"], Value::Null)),
        (
            "invalidation.max_header_length",
            header(
                &["invalidation", "max_header_length"],
                setting(&["http_cache", "invalidation", "max_header_length"]),
            ),
        ),
        (
            "invalidation.xkey.glue",
            header(&["invalidation", "xkey", "glue"], Value::from(" ")),
        ),
    ] {
        container.set_parameter(&format!("api_platform.http_cache.{name}"), value)?;
    }
    Ok(())
}

/// `normalizeDefaults()`: what a resource does not know is an extra
/// property.
pub fn normalize_defaults(defaults: &PhpArray) -> PhpArray {
    let mut extra = config::array(defaults, "extra_properties");
    let mut normalized = PhpArray::new();
    for (name, value) in defaults {
        match config::key(name).as_str() {
            "extra_properties" | "parameters" => {}
            // `load()` adds the second name itself when there is no documentation.
            known if RESOURCE.contains(&known) || known == HIDE_HYDRA => {
                normalized.insert(name.clone(), value.clone());
            }
            _ => {
                extra.insert(name.clone(), value.clone());
            }
        }
    }
    // PHP writes the extra properties first.
    let mut complete = php_array!["extra_properties" => extra];
    for (name, value) in &normalized {
        complete.insert(name.clone(), value.clone());
    }
    complete
}
