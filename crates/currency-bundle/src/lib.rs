//! Port of sylius/currency-bundle: currencies and exchange rates.
//!
//! Upstream: sylius/currency-bundle

mod constants;
pub mod doctrine;
pub mod form;
mod resources;
pub mod twig;
pub mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use resource_bundle::compiler::add_to_composite;
use resource_bundle::driver::DOCTRINE_ORM;
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use resource_bundle::resource_node::add_resources_section;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::resources::RESOURCES;

const ALIAS: &str = "sylius_currency";

/// The bundle of sylius/currency-bundle.
#[derive(Debug)]
pub struct SyliusCurrencyBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusCurrencyBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\CurrencyBundle\\SyliusCurrencyBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\CurrencyBundle\\DependencyInjection\\SyliusCurrencyExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/CurrencyBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        form::declare();
        twig::declare();
        validator::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Currency\\Model")?;
        add_passes(
            container,
            &[(
                "Sylius\\Bundle\\CurrencyBundle\\DependencyInjection\\Compiler\\CompositeCurrencyContextPass",
                register_contexts,
            )],
        )?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new(ALIAS)?;
        let root = tree.get_root_node().children();
        root.scalar_node("driver")?
            .default_value(DOCTRINE_ORM)?
            .cannot_be_empty()?;
        add_resources_section(&root, &RESOURCES)?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services/integrations/doctrine/orm")?;
        register_resources(
            ALIAS,
            "sylius",
            config,
            &config::array(config, "resources"),
            &mut services.container(),
        )?;
        services.load("services")?;
        autoconfigure(&mut services.container());
        Ok(())
    }
}

/// The tag of each attribute of a service.
fn autoconfigure(container: &mut ContainerBuilder) {
    tag_attribute(
        container,
        "Sylius\\Bundle\\CurrencyBundle\\Attribute\\AsCurrencyContext",
        "sylius.context.currency",
        vec![TagValue::new("priority", 0, 0)],
    );
}

/// The services that find the currency, by priority.
fn register_contexts(container: &mut ContainerBuilder) -> Result<()> {
    add_to_composite(
        container,
        "sylius.context.currency",
        "sylius.context.currency.composite",
        "sylius.context.currency",
        "addContext",
    )?;
    container.set_alias(
        "Sylius\\Component\\Currency\\Context\\CurrencyContextInterface",
        "sylius.context.currency",
    )?;
    Ok(())
}
