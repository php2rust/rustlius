//! The settings of a route with the type `sylius.resource`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Routing/Configuration.php

use php2rs_compatibility_tools::value::Value;
use symfony_config::Error;
use symfony_config::definition::ConfigurationInterface;
use symfony_config::definition::builder::TreeBuilder;

/// `Sylius\Bundle\ResourceBundle\Routing\Configuration`.
pub struct Configuration;

impl ConfigurationInterface for Configuration {
    fn get_config_tree_builder(&self) -> Result<TreeBuilder, Error> {
        let tree = TreeBuilder::new("routing")?;
        let root = tree.get_root_node().children();
        root.scalar_node("alias")?
            .is_required()?
            .cannot_be_empty()?;
        root.scalar_node("path")?.default_value(Value::Null)?;
        root.scalar_node("identifier")?.default_value("id")?;
        root.array_node("criteria", None)?
            .use_attribute_as_key("identifier", true)
            .scalar_prototype()?;
        root.boolean_node("filterable")?;
        root.variable_node("form")?.cannot_be_empty()?;
        root.scalar_node("serialization_version")?
            .cannot_be_empty()?;
        root.scalar_node("section")?.cannot_be_empty()?;
        root.scalar_node("redirect")?.cannot_be_empty()?;
        root.scalar_node("templates")?.cannot_be_empty()?;
        root.scalar_node("grid")?.cannot_be_empty()?;
        root.boolean_node("permission")?.default_value(false)?;
        root.scalar_node("condition")?.cannot_be_empty()?;
        root.array_node("except", None)?.scalar_prototype()?;
        root.array_node("only", None)?.scalar_prototype()?;
        root.variable_node("vars")?.cannot_be_empty()?;
        Ok(tree)
    }
}
