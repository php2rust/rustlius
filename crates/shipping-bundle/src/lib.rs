//! Port of sylius/shipping-bundle: shipments, shipping methods and their rules.
//!
//! Upstream: sylius/shipping-bundle

pub mod assigner;
mod constants;
pub mod doctrine;
pub mod form;
mod resources;
pub mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::pass::add_passes;
use package_bundle::registry::{ResolverRegistry, TypeRegistry, tagged_references};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use resource_bundle::resource_node::{add_driver, add_resources_section, add_validation_groups};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::resources::RESOURCES;

const ALIAS: &str = "sylius_shipping";

/// The bundle of sylius/shipping-bundle.
#[derive(Debug)]
pub struct SyliusShippingBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusShippingBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\ShippingBundle\\SyliusShippingBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\ShippingBundle\\DependencyInjection\\SyliusShippingExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/ShippingBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        form::declare();
        validator::declare();
        assigner::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Shipping\\Model")?;
        add_passes(
            container,
            &[
                (
                    "Sylius\\Bundle\\ShippingBundle\\DependencyInjection\\Compiler\\CompositeShippingMethodEligibilityCheckerPass",
                    set_eligibility_checkers,
                ),
                (
                    "Sylius\\Bundle\\ShippingBundle\\DependencyInjection\\Compiler\\RegisterCalculatorsPass",
                    register_calculators,
                ),
                (
                    "Sylius\\Bundle\\ShippingBundle\\DependencyInjection\\Compiler\\RegisterRuleCheckersPass",
                    register_rule_checkers,
                ),
                (
                    "Sylius\\Bundle\\ShippingBundle\\DependencyInjection\\Compiler\\RegisterShippingMethodsResolversPass",
                    register_resolvers,
                ),
            ],
        )?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new(ALIAS)?;
        let root = tree.get_root_node().add_defaults_if_not_set().children();
        add_validation_groups(&root, "shipping_method_rule")?;
        add_validation_groups(&root, "shipping_method_calculator")?;
        add_driver(&root)?;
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
        services.container().set_parameter(
            "sylius.shipping.shipping_method_rule.validation_groups",
            config::at(
                config::get(config, "shipping_method_rule"),
                "validation_groups",
            )
            .clone(),
        )?;
        services.container().set_parameter(
            "sylius.shipping.shipping_method_calculator.validation_groups",
            config::at(
                config::get(config, "shipping_method_calculator"),
                "validation_groups",
            )
            .clone(),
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
        "Sylius\\Bundle\\ShippingBundle\\Attribute\\AsShippingCalculator",
        "sylius.shipping_calculator",
        vec![
            TagValue::new("calculator", 0, Value::Null),
            TagValue::new("label", 1, Value::Null),
            TagValue::new("form_type", 2, Value::Null).of("formType"),
            TagValue::new("priority", 3, 0),
        ],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\ShippingBundle\\Attribute\\AsShippingMethodResolver",
        "sylius.shipping_method_resolver",
        vec![
            TagValue::new("type", 0, Value::Null),
            TagValue::new("label", 1, Value::Null),
            TagValue::new("priority", 2, 0),
        ],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\ShippingBundle\\Attribute\\AsShippingMethodRuleChecker",
        "sylius.shipping_method_rule_checker",
        vec![
            TagValue::new("type", 0, Value::Null),
            TagValue::new("label", 1, Value::Null),
            TagValue::new("form_type", 2, Value::Null).of("formType"),
            TagValue::new("priority", 3, 0),
        ],
    );
}

/// The checkers that decide if a shipping method is possible.
fn set_eligibility_checkers(container: &mut ContainerBuilder) -> Result<()> {
    if container.has("sylius.checker.shipping_method_eligibility") {
        let checkers = tagged_references(container, "sylius.shipping_method_eligibility_checker")?;
        container
            .get_definition("sylius.checker.shipping_method_eligibility")?
            .set_arguments(php_array![checkers]);
    }
    Ok(())
}

/// The calculators of the shipping costs.
fn register_calculators(container: &mut ContainerBuilder) -> Result<()> {
    TypeRegistry {
        registry: "sylius.registry.shipping_calculator",
        forms: "sylius.form_registry.shipping_calculator",
        tag: "sylius.shipping_calculator",
        key: "calculator",
        required: &["calculator", "label"],
        message: "Tagged shipping calculators needs to have `calculator` and `label` attributes.",
        parameter: "sylius.shipping_calculators",
    }
    .fill(container)
}

/// The rules of a shipping method.
fn register_rule_checkers(container: &mut ContainerBuilder) -> Result<()> {
    TypeRegistry { registry: "sylius.registry.shipping_method_rule_checker", forms: "sylius.form_registry.shipping_method_rule_checker", tag: "sylius.shipping_method_rule_checker", key: "type", required: &["type", "label", "form_type"], message: "Tagged shipping method rule checker `{id}` needs to have `type`, `form_type` and `label` attributes.", parameter: "sylius.shipping_method_rules" }.fill(container)
}

/// The services that find the shipping methods.
fn register_resolvers(container: &mut ContainerBuilder) -> Result<()> {
    ResolverRegistry {
        registry: "sylius.registry.shipping_methods_resolver",
        tag: "sylius.shipping_method_resolver",
        message: "Tagged shipping methods resolvers need to have `type` and `label` attributes.",
        parameter: "sylius.shipping_method_resolvers",
    }
    .fill(container)
}
