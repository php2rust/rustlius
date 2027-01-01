//! Where the objects of a model are kept: `filesystem`, `doctrine`, a
//! service of the application, `propel1` and `propel2`.
//!
//! Upstream: payum/payum-bundle DependencyInjection/Factory/Storage

use package_bundle::Services;
use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::Error as ConfigError;
use symfony_config::definition::builder::NodeBuilder;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::{Error, Result};

const PREFIX: &str = "payum.storage.";

/// `addConfiguration()` of each factory.
pub fn configure<P: BuilderParent>(
    storage: &NodeBuilder<P>,
) -> std::result::Result<(), ConfigError> {
    let options = storage.array_node("filesystem", None)?.children();
    options
        .scalar_node("storage_dir")?
        .is_required()?
        .cannot_be_empty()?;
    options.scalar_node("id_property")?.default_null()?;
    for (name, option) in [("doctrine", "driver"), ("custom", "service")] {
        storage
            .array_node(name, None)?
            .before_normalization()
            .if_string()
            .then(move |value| Ok(Value::from(php_array![option => value])))
            .end()?
            .children()
            .scalar_node(option)?
            .is_required()?
            .cannot_be_empty()?;
    }
    storage.array_node("propel1", None)?;
    storage.array_node("propel2", None)?;
    Ok(())
}

/// The service of the storage of `class`, and its id.
pub fn create(class: &str, storage: &Value, services: &Services<'_>) -> Result<String> {
    let (kind, options) = storage
        .as_array()
        .into_iter()
        .flat_map(PhpArray::iter)
        .map(|(kind, options)| (config::key(kind), options))
        .find(|(kind, _)| kind != "extension")
        .ok_or_else(|| Error::runtime("StorageFactoryName not found"))?;
    let option = |name: &str| config::at(options, name).clone();
    let (file, parent, arguments) = match kind.as_str() {
        "filesystem" => (
            Some("storage/filesystem".to_owned()),
            format!("{PREFIX}filesystem.prototype"),
            vec![
                (0, option("storage_dir")),
                (1, class.into()),
                (2, option("id_property")),
            ],
        ),
        "doctrine" => {
            let driver = config::string(&option("driver"));
            (
                Some(format!("storage/doctrine.{driver}")),
                format!("{PREFIX}doctrine.{driver}"),
                vec![(1, class.into())],
            )
        }
        "custom" => (None, config::string(&option("service")), Vec::new()),
        propel => (
            Some(format!("storage/{propel}")),
            format!("{PREFIX}{propel}"),
            vec![(0, class.into())],
        ),
    };
    if let Some(file) = file {
        services.load(&file)?;
    }
    let definition = Definition::child(&parent);
    for (index, value) in arguments {
        definition.replace_argument(index, value)?;
    }
    definition.set_public(true);
    let name = class.replace("\\\\", "_").replace('\\', "_");
    let id = format!("{PREFIX}{}", name.to_ascii_lowercase());
    services.container().set_definition(&id, definition)?;
    Ok(id)
}

/// `loadStorages()`: the storage of each model, and the extension that
/// saves the models of a payment.
pub fn add_all(storages: &PhpArray, services: &Services<'_>) -> Result<()> {
    for (class, storage) in storages {
        let class = config::key(class);
        let id = create(&class, storage, services)?;
        let mut container = services.container();
        container
            .get_definition(&id)?
            .add_tag("payum.storage", php_array!["model_class" => class]);
        let definition = Definition::child("payum.extension.storage.prototype");
        definition
            .replace_argument(0, reference(&*id))?
            .set_public(true);
        let extension = config::at(storage, "extension");
        if config::at(extension, "all").is_truthy() {
            definition.add_tag("payum.extension", php_array!["all" => true]);
        } else {
            for (list, attribute) in [("gateways", "gateway"), ("factories", "factory")] {
                let names = config::at(extension, list).as_array();
                for name in names.into_iter().flat_map(PhpArray::values) {
                    definition.add_tag("payum.extension", php_array![attribute => name.clone()]);
                }
            }
        }
        container.set_definition(&id.replace(".storage.", ".extension.storage."), definition)?;
    }
    Ok(())
}
