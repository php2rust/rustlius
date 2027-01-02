//! Port of sylius/taxation-bundle: tax categories and rates.
//!
//! Upstream: sylius/taxation-bundle

mod constants;
pub mod doctrine;
pub mod form;
mod resources;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::pass::add_passes;
use package_bundle::registry::{reference, require, tagged};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use resource_bundle::resource_node::resources_tree;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::resources::RESOURCES;

const ALIAS: &str = "sylius_taxation";

/// The bundle of sylius/taxation-bundle.
#[derive(Debug)]
pub struct SyliusTaxationBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusTaxationBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\TaxationBundle\\SyliusTaxationBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\TaxationBundle\\DependencyInjection\\SyliusTaxationExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/TaxationBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        form::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Taxation\\Model")?;
        add_passes(
            container,
            &[(
                "Sylius\\Bundle\\TaxationBundle\\DependencyInjection\\Compiler\\RegisterCalculatorsPass",
                register_calculators,
            )],
        )?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        resources_tree(ALIAS, &RESOURCES)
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
        "Sylius\\Bundle\\TaxationBundle\\Attribute\\AsTaxCalculator",
        "sylius.tax_calculator",
        vec![
            TagValue::new("calculator", 0, Value::Null),
            TagValue::new("priority", 1, 0),
        ],
    );
}

/// The calculators of a tax.
fn register_calculators(container: &mut ContainerBuilder) -> Result<()> {
    const REGISTRY: &str = "sylius.registry.tax_calculator";
    if !container.has_definition(REGISTRY) {
        return Ok(());
    }
    let registry = container.get_definition(REGISTRY)?;
    let mut calculators = PhpArray::new();
    for (id, attributes) in tagged(container, "sylius.tax_calculator")? {
        require(
            &attributes,
            &["calculator"],
            "Tagged taxation calculators needs to have `calculator` attribute.",
        )?;
        let name = config::get(&attributes, "calculator").clone();
        calculators.insert(config::string(&name).as_str(), name.clone());
        registry.add_method_call("register", php_array![name, reference(id)], false)?;
    }
    container.set_parameter("sylius.tax_calculators", calculators)
}
