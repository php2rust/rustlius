//! The configuration `payum`.
//!
//! Upstream: payum/payum-bundle DependencyInjection/MainConfiguration.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{NodeBuilder, TreeBuilder};
use symfony_config::{Class, Error};

use crate::storage;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("payum")?;
    let options = tree.get_root_node().children();
    let security = options.array_node("security", None)?.is_required()?;
    add_one_storage(
        &security.children(),
        "token_storage",
        "Only one token storage could be configured.",
    )?;
    let dynamic = options.array_node("dynamic_gateways", None)?.children();
    dynamic.boolean_node("sonata_admin")?.default_false()?;
    add_one_storage(
        &dynamic,
        "config_storage",
        "Only one config storage could be configured.",
    )?;
    dynamic
        .array_node("encryption", None)?
        .children()
        .scalar_node("defuse_secret_key")?
        .cannot_be_empty()?;
    options
        .array_node("gateways", None)?
        .use_attribute_as_key("name", true)
        .variable_prototype()?
        .treat_null_like(PhpArray::new());
    add_storages(&options)?;
    Ok(tree)
}

fn add_storages<P: BuilderParent>(options: &NodeBuilder<P>) -> Result<(), Error> {
    let node = options
        .array_node("storages", None)?
        .use_attribute_as_key("key", true)
        .array_prototype()?;
    node.validate().always_then(require_one_kind).end()?;
    let storage = node.children();
    let extension = storage
        .array_node("extension", None)?
        .add_defaults_if_not_set()
        .children();
    extension.boolean_node("all")?.default_value(true)?;
    for name in ["gateways", "factories"] {
        extension
            .array_node(name, None)?
            .use_attribute_as_key("key", true)
            .scalar_prototype()?;
    }
    storage::configure(&storage)
}

/// The storage `name` of one class.
fn add_one_storage<P: BuilderParent>(
    options: &NodeBuilder<P>,
    name: &str,
    message: &'static str,
) -> Result<(), Error> {
    let storages = options.array_node(name, None)?.is_required()?;
    storages
        .validate()
        .always_then(move |storages| {
            if storages.as_array().is_some_and(|all| all.len() > 1) {
                return Err(logic(message));
            }
            Ok(storages)
        })
        .end()?;
    let storage = storages
        .use_attribute_as_key("key", true)
        .array_prototype()?;
    storage.validate().always_then(require_one_kind).end()?;
    storage::configure(&storage.children())
}

/// A storage has one kind, and `extension`, which is no kind.
fn require_one_kind(storage: Value) -> Result<Value, Error> {
    let kinds = storage.as_array().map_or(0, |storage| {
        storage.len() - usize::from(storage.contains_key(&"extension".into()))
    });
    match kinds {
        0 => Err(logic("At least one storage must be configured.")),
        1 => Ok(storage),
        _ => Err(logic("Only one storage per entry could be selected")),
    }
}

fn logic(message: &str) -> Error {
    Error::new(Class::Logic, message.to_owned())
}
