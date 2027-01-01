//! The configuration `liip_imagine`.
//!
//! Upstream: liip/imagine-bundle DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{NodeBuilder, TreeBuilder};
use symfony_config::{Class, Error};
use symfony_dependency_injection::bundle_support::config;
use symfony_deprecation_contracts::trigger_deprecation;

use crate::factory::{loader, resolver};

/// `ControllerConfig::REDIRECT_RESPONSE_CODES`.
const REDIRECT_CODES: [i64; 6] = [201, 301, 302, 303, 307, 308];
const CONTROLLER: &str = "Liip\\ImagineBundle\\Controller\\ImagineController";

/// `getConfigTreeBuilder()`; a `-` in the name of a filter set becomes
/// `_` when `normalize_names` is true.
pub fn tree(normalize_names: bool) -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("liip_imagine")?;
    let root = tree.get_root_node();
    let options = root.children();
    let resolvers = options
        .array_node("resolvers", None)?
        .use_attribute_as_key("name", true);
    let prototype = resolvers.array_prototype()?.perform_no_deep_merging();
    resolver::configure(&prototype.children())?;
    resolvers
        .validate()
        .always_then(|resolvers| require_kind(resolvers, "Resolver"))
        .end()?;
    let loaders = options
        .array_node("loaders", None)?
        .use_attribute_as_key("name", true);
    loader::configure(&loaders.array_prototype()?.children())?;
    loaders
        .validate()
        .always_then(|loaders| require_kind(loaders, "Loader"))
        .end()?;
    root.before_normalization()
        .always_then(add_default_places)
        .end()?;
    root.fix_xml_config("filter_set", Some(b"filter_sets"));
    options
        .scalar_node("driver")?
        .default_value("gd")?
        .validate()
        .if_true_with(|driver| {
            !["gd", "imagick", "gmagick", "vips"].contains(&config::string(driver).as_str())
        })
        .then_invalid("Invalid imagine driver specified: %s")
        .end()?;
    options.scalar_node("cache")?.default_value("default")?;
    options.scalar_node("cache_base_path")?.default_value("")?;
    options
        .scalar_node("data_loader")?
        .default_value("default")?;
    options.scalar_node("default_image")?.default_null()?;
    add_default_settings(&options)?;
    add_controller(&options)?;
    options
        .boolean_node("normalize_filter_set_names")?
        .default_null()?;
    add_filter_sets(&options, normalize_names)?;
    add_twig(&options)?;
    options.boolean_node("enqueue")?.default_false()?;
    options
        .array_node("messenger", None)?
        .can_be_enabled(None)?;
    options
        .boolean_node("templating")?
        .default_value(true)?
        .validate()
        .if_true()
        .then(|value| {
            deprecate("Symfony templating integration has been deprecated since LiipImagineBundle 2.2 and will be removed in 3.0. Use Twig and use \"false\" as \"liip_imagine.templating\" value instead.");
            Ok(value)
        })
        .end()?;
    let webp = options
        .array_node("webp", None)?
        .add_defaults_if_not_set()
        .children();
    webp.boolean_node("generate")?.default_false()?;
    webp.integer_node("quality")?.default_value(100)?;
    webp.scalar_node("cache")?.default_null()?;
    webp.scalar_node("data_loader")?.default_null()?;
    add_named_options(&webp, "post_processors", true)?;
    Ok(tree)
}

/// `@trigger_error($message, E_USER_DEPRECATED)`.
fn deprecate(message: &str) {
    trigger_deprecation(b"", b"", message.as_bytes());
}

/// Each place must have a kind.
fn require_kind(places: Value, title: &str) -> Result<Value, Error> {
    for (name, place) in places.as_array().into_iter().flat_map(PhpArray::iter) {
        if !place.is_truthy() {
            return Err(Error::new(
                Class::InvalidConfiguration,
                format!(
                    "{title} \"{}\" must have a factory configured",
                    config::key(name)
                ),
            ));
        }
    }
    Ok(places)
}

/// The places `default`, when the application does not set them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature of the callback"
)]
fn add_default_places(value: Value) -> Result<Value, Error> {
    let mut options = value.as_array().cloned().unwrap_or_default();
    for (name, kind, title) in [
        ("loaders", "filesystem", "Loaders"),
        ("resolvers", "web_path", "Resolvers"),
    ] {
        let places = config::get(&options, name);
        if places.is_truthy() && places.as_array().is_none() {
            return Err(Error::new(Class::Logic, format!("{title} has to be array")));
        }
        let mut places = places.as_array().cloned().unwrap_or_default();
        if !places.contains_key(&"default".into()) {
            places.insert("default", Value::from(php_array![kind => Value::Null]));
        }
        options.insert(name, Value::Array(places));
    }
    Ok(Value::Array(options))
}

/// Names, each with options that only the filter knows.
fn add_named_options<P: BuilderParent>(
    section: &NodeBuilder<P>,
    name: &str,
    is_empty_by_default: bool,
) -> Result<(), Error> {
    let node = section.array_node(name, None)?;
    if is_empty_by_default {
        node.default_value(PhpArray::new())?;
    }
    node.use_attribute_as_key("name", true)
        .array_prototype()?
        .use_attribute_as_key("name", true)
        .ignore_extra_keys(false)
        .variable_prototype()?;
    Ok(())
}

/// The settings of a filter set that have one value.
const SETTINGS: [&str; 8] = [
    "quality",
    "jpeg_quality",
    "png_compression_level",
    "png_compression_filter",
    "format",
    "cache",
    "data_loader",
    "default_image",
];

fn add_default_settings<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let settings = options
        .array_node("default_filter_set_settings", None)?
        .add_defaults_if_not_set()
        .children();
    for name in SETTINGS {
        let setting = settings.scalar_node(name)?;
        if name == "quality" {
            setting.default_value(100)?;
        } else {
            setting.default_null()?;
        }
        if name == "format" {
            settings.boolean_node("animated")?.default_false()?;
        }
    }
    add_named_options(&settings, "filters", false)?;
    add_named_options(&settings, "post_processors", true)
}

fn add_filter_sets<P: BuilderParent>(
    options: &NodeBuilder<P>,
    normalize_names: bool,
) -> Result<(), Error> {
    let settings = options
        .array_node("filter_sets", None)?
        .normalize_keys(normalize_names)
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .fix_xml_config("filter", Some(b"filters"))
        .children();
    for name in SETTINGS {
        settings.scalar_node(name)?;
        if name == "format" {
            settings.boolean_node("animated")?;
        }
    }
    add_named_options(&settings, "filters", false)?;
    add_named_options(&settings, "post_processors", true)
}

fn add_controller<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let controller = options
        .array_node("controller", None)?
        .add_defaults_if_not_set()
        .children();
    controller
        .scalar_node("filter_action")?
        .default_value(format!("{CONTROLLER}::filterAction"))?;
    controller
        .scalar_node("filter_runtime_action")?
        .default_value(format!("{CONTROLLER}::filterRuntimeAction"))?;
    controller
        .integer_node("redirect_response_code")?
        .default_value(302)?
        .validate()
        .if_true_with(|code| !matches!(code, Value::Int(code) if REDIRECT_CODES.contains(code)))
        .then_invalid(
            "Invalid redirect response code \"%s\" (must be 201, 301, 302, 303, 307, or 308).",
        )
        .end()?;
    controller.boolean_node("debug")?.default_null()?;
    Ok(())
}

fn add_twig<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let twig = options
        .array_node("twig", None)?
        .add_defaults_if_not_set()
        .children();
    twig.enum_node("mode")?
        .default_value("legacy")?
        .values(["none", "lazy", "legacy"].map(Value::from).to_vec())?
        .validate()
        .if_true_with(|mode| config::string(mode) == "legacy")
        .then(|mode| {
            deprecate("Twig \"legacy\" mode has been deprecated and will be removed in 3.0. Use \"none\" or \"lazy\".");
            Ok(mode)
        })
        .end()?;
    twig.scalar_node("assets_version")?.default_null()?;
    Ok(())
}
