//! Where a picture comes from: `stream`, `filesystem`, `flysystem`,
//! `asset_mapper` and `chain`.
//!
//! Upstream: liip/imagine-bundle DependencyInjection/Factory/Loader

use std::path::Path;

use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::Error as ConfigError;
use symfony_config::definition::builder::NodeBuilder;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

use super::{PUBLIC_DIRECTORY, kind};
use crate::MIME_TYPES;

/// The services of the loaders, and their tag.
const PREFIX: &str = "liip_imagine.binary.loader";
const LOCATOR: &str = "liip_imagine.binary.locator";

/// `addConfiguration()` of each factory.
pub fn configure<P: BuilderParent>(
    loader: &NodeBuilder<P>,
) -> std::result::Result<(), ConfigError> {
    let options = loader.array_node("stream", None)?.children();
    options
        .scalar_node("wrapper")?
        .is_required()?
        .cannot_be_empty()?;
    options.scalar_node("context")?.default_null()?;
    configure_filesystem(&loader.array_node("filesystem", None)?.children())?;
    loader
        .array_node("flysystem", None)?
        .children()
        .scalar_node("filesystem_service")?
        .is_required()?
        .cannot_be_empty()?;
    loader.array_node("asset_mapper", None)?;
    loader
        .array_node("chain", None)?
        .children()
        .array_node("loaders", None)?
        .is_required()?
        .scalar_prototype()?
        .cannot_be_empty()?;
    Ok(())
}

fn configure_filesystem<P: BuilderParent>(
    options: &NodeBuilder<P>,
) -> std::result::Result<(), ConfigError> {
    options
        .enum_node("locator")?
        .values(
            ["filesystem", "filesystem_insecure"]
                .map(Value::from)
                .to_vec(),
        )?
        .default_value("filesystem")?;
    options
        .array_node("data_root", None)?
        .before_normalization()
        .if_string()
        .then(|directory| Ok(Value::from(php_array![directory])))
        .end()?
        .treat_null_like(PhpArray::new())
        .treat_false_like(PhpArray::new())
        .default_value(php_array![PUBLIC_DIRECTORY])?
        .scalar_prototype()?
        .cannot_be_empty()?;
    options
        .boolean_node("allow_unresolvable_data_roots")?
        .default_false()?;
    let bundles = options
        .array_node("bundle_resources", None)?
        .add_defaults_if_not_set()
        .children();
    bundles.boolean_node("enabled")?.default_false()?;
    bundles
        .enum_node("access_control_type")?
        .values(["blacklist", "whitelist"].map(Value::from).to_vec())?
        .default_value("blacklist")?;
    bundles
        .array_node("access_control_list", None)?
        .default_value(PhpArray::new())?
        .scalar_prototype()?
        .cannot_be_empty()?;
    Ok(())
}

/// `create()` of the factory that `loader` names.
pub fn create(container: &mut ContainerBuilder, name: &str, loader: &Value) -> Result<()> {
    let Some((kind, options)) = kind(loader) else {
        return Ok(());
    };
    let option = |name: &str| config::get(&options, name).clone();
    let mime_types = Value::from(container.get_definition(MIME_TYPES)?);
    let (prototype, arguments) = match kind.as_str() {
        "stream" => ("stream", vec![option("wrapper"), option("context")]),
        "filesystem" => {
            let locator = locator(container, &options)?;
            ("filesystem", vec![mime_types.clone(), mime_types, locator])
        }
        "asset_mapper" => {
            let locator = Definition::child(&format!("{LOCATOR}.asset_mapper"));
            locator.replace_argument(0, reference("asset_mapper"))?;
            let locator = Value::from(locator);
            ("filesystem", vec![mime_types.clone(), mime_types, locator])
        }
        "flysystem" => {
            let storage = reference(config::string(&option("filesystem_service")));
            ("flysystem2", vec![mime_types, storage])
        }
        _ => {
            let mut loaders = PhpArray::new();
            for (_, loader) in &config::array(&options, "loaders") {
                let loader = config::string(loader);
                loaders.insert(loader.as_str(), reference(format!("{PREFIX}.{loader}")));
            }
            ("chain", vec![Value::Array(loaders)])
        }
    };
    let definition = Definition::child(&format!("{PREFIX}.prototype.{prototype}"));
    for (index, value) in (0_i64..).zip(arguments) {
        definition.replace_argument(index, value)?;
    }
    definition
        .add_tag(PREFIX, php_array!["loader" => name])
        .set_public(true);
    container
        .set_definition(&format!("{PREFIX}.{name}"), definition)
        .map(drop)
}

/// The service that finds a file in the directories of `options`.
fn locator(container: &mut ContainerBuilder, options: &PhpArray) -> Result<Value> {
    let kind = config::string(config::get(options, "locator"));
    let locator = Definition::child(&format!("{LOCATOR}.{kind}"));
    let mut roots = config::array(options, "data_root");
    let bundles = config::array(options, "bundle_resources");
    if config::truthy(&bundles, "enabled") {
        roots = config::merge(&roots, &bundle_directories(container, &bundles)?);
    }
    locator.replace_argument(0, roots)?.replace_argument(
        1,
        config::get(options, "allow_unresolvable_data_roots").clone(),
    )?;
    Ok(Value::from(locator))
}

/// The public directories of the bundles, on the disk.
fn bundle_directories(container: &mut ContainerBuilder, options: &PhpArray) -> Result<PhpArray> {
    let listed = config::array(options, "access_control_list");
    let allows = config::string(config::get(options, "access_control_type")) == "whitelist";
    let bundles = container.get_parameter("kernel.bundles_metadata")?;
    let mut directories = PhpArray::new();
    for (name, bundle) in bundles.as_array().into_iter().flat_map(PhpArray::iter) {
        let bundle_path = config::string(config::at(bundle, "path"));
        let path = format!("{bundle_path}/Resources/public");
        let text = config::key(name);
        let is_listed = listed.values().any(|listed| config::string(listed) == text);
        if allows == is_listed && Path::new(&path).is_dir() {
            directories.insert(name.clone(), Value::from(path));
        }
    }
    Ok(directories)
}
