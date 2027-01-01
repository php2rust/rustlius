//! Where a changed picture is kept: `web_path`, `flysystem` and
//! `format_extension`.
//!
//! Upstream: liip/imagine-bundle DependencyInjection/Factory/Resolver

use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{Value, php_array};
use symfony_config::Error as ConfigError;
use symfony_config::definition::builder::NodeBuilder;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

use super::{PUBLIC_DIRECTORY, kind};

/// The services of the resolvers, and their tag.
const PREFIX: &str = "liip_imagine.cache.resolver";

/// `addConfiguration()` of each factory.
pub fn configure<P: BuilderParent>(
    resolver: &NodeBuilder<P>,
) -> std::result::Result<(), ConfigError> {
    let options = resolver.array_node("web_path", None)?.children();
    options
        .scalar_node("web_root")?
        .default_value(PUBLIC_DIRECTORY)?
        .cannot_be_empty()?;
    options
        .scalar_node("cache_prefix")?
        .default_value("media/cache")?
        .cannot_be_empty()?;
    let options = resolver.array_node("flysystem", None)?.children();
    options
        .scalar_node("filesystem_service")?
        .is_required()?
        .cannot_be_empty()?;
    options.scalar_node("cache_prefix")?.default_value("")?;
    options
        .scalar_node("root_url")?
        .is_required()?
        .cannot_be_empty()?;
    options
        .enum_node("visibility")?
        .values(
            ["public", "private", "noPredefinedVisibility"]
                .map(Value::from)
                .to_vec(),
        )?
        .default_value("public")?;
    resolver
        .array_node("format_extension", None)?
        .children()
        .scalar_node("resolver")?
        .is_required()?
        .cannot_be_empty()?;
    Ok(())
}

/// `create()` of the factory that `resolver` names.
pub fn create(container: &mut ContainerBuilder, name: &str, resolver: &Value) -> Result<()> {
    let Some((kind, options)) = kind(resolver) else {
        return Ok(());
    };
    let option = |name: &str| config::get(&options, name).clone();
    let (prototype, arguments) = match kind.as_str() {
        "web_path" => (
            "web_path",
            vec![(2, option("web_root")), (3, option("cache_prefix"))],
        ),
        "flysystem" => (
            "flysystem2",
            vec![
                (0, reference(config::string(&option("filesystem_service")))),
                (2, option("root_url")),
                (3, option("cache_prefix")),
                (4, option("visibility")),
            ],
        ),
        _ => {
            let decorated = format!("{PREFIX}.{}", config::string(&option("resolver")));
            ("format_extension", vec![(0, reference(decorated))])
        }
    };
    let definition = Definition::child(&format!("{PREFIX}.prototype.{prototype}"));
    for (index, value) in arguments {
        definition.replace_argument(index, value)?;
    }
    definition.add_tag(PREFIX, php_array!["resolver" => name]);
    container
        .set_definition(&format!("{PREFIX}.{name}"), definition)
        .map(drop)
}
