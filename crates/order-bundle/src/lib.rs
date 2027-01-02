//! Port of sylius/order-bundle: orders, the cart and their processors.
//!
//! Upstream: sylius/order-bundle

pub mod adder;
mod constants;
pub mod context;
pub mod controller;
pub mod doctrine;
pub mod factory;
pub mod form;
pub mod number_assigner;
pub mod number_generator;
pub mod remover;
pub mod resetter;
mod resources;
pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use resource_bundle::compiler::add_to_composite;
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use resource_bundle::resource_node::{add_driver, add_resources_section};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::resources::RESOURCES;

const ALIAS: &str = "sylius_order";

/// The bundle of sylius/order-bundle.
#[derive(Debug)]
pub struct SyliusOrderBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusOrderBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\OrderBundle\\SyliusOrderBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\OrderBundle\\DependencyInjection\\SyliusOrderExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/OrderBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        form::declare();
        controller::declare();
        twig::declare();
        number_generator::declare();
        context::declare();
        resetter::declare();
        remover::declare();
        number_assigner::declare();
        factory::declare();
        adder::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Order\\Model")?;
        add_passes(
            container,
            &[
                (
                    "Sylius\\Bundle\\OrderBundle\\DependencyInjection\\Compiler\\RegisterProcessorsPass",
                    register_processors,
                ),
                (
                    "Sylius\\Bundle\\OrderBundle\\DependencyInjection\\Compiler\\RegisterCartContextsPass",
                    register_cart_contexts,
                ),
                (
                    "Sylius\\Bundle\\OrderBundle\\DependencyInjection\\Compiler\\TagResettableCartContextsPass",
                    tag_resettable_cart_contexts,
                ),
            ],
        )?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new(ALIAS)?;
        let root = tree.get_root_node().add_defaults_if_not_set().children();
        add_driver(&root)?;
        add_resources_section(&root, &RESOURCES)?;
        let expiration = root
            .array_node("expiration", None)?
            .add_defaults_if_not_set()
            .children();
        expiration
            .scalar_node("cart")?
            .default_value("2 days")?
            .cannot_be_empty()?;
        expiration
            .scalar_node("order")?
            .default_value("5 days")?
            .cannot_be_empty()?;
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
        let expiration = &config::array(config, "expiration");
        services.container().set_parameter(
            "sylius_order.cart_expiration_period",
            config::get(expiration, "cart").clone(),
        )?;
        services.container().set_parameter(
            "sylius_order.order_expiration_period",
            config::get(expiration, "order").clone(),
        )?;
        autoconfigure(&mut services.container());
        Ok(())
    }
}

/// The tag of each attribute of a service.
fn autoconfigure(container: &mut ContainerBuilder) {
    tag_attribute(
        container,
        "Sylius\\Bundle\\OrderBundle\\Attribute\\AsCartContext",
        "sylius.context.cart",
        vec![TagValue::new("priority", 0, 0)],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\OrderBundle\\Attribute\\AsOrderProcessor",
        "sylius.order_processor",
        vec![TagValue::new("priority", 0, 0)],
    );
}

/// The processors of an order, by priority.
fn register_processors(container: &mut ContainerBuilder) -> Result<()> {
    add_to_composite(
        container,
        "sylius.order_processing.order_processor",
        "sylius.order_processing.order_processor.composite",
        "sylius.order_processor",
        "addProcessor",
    )?;
    container.set_alias(
        "Sylius\\Component\\Order\\Processor\\OrderProcessorInterface",
        "sylius.order_processing.order_processor",
    )?;
    Ok(())
}

/// The services that find the cart, by priority.
fn register_cart_contexts(container: &mut ContainerBuilder) -> Result<()> {
    add_to_composite(
        container,
        "sylius.context.cart",
        "sylius.context.cart.composite",
        "sylius.context.cart",
        "addContext",
    )?;
    container.set_alias(
        "Sylius\\Component\\Order\\Context\\CartContextInterface",
        "sylius.context.cart",
    )?;
    Ok(())
}

/// A cart context that can be reset is reset after each request.
fn tag_resettable_cart_contexts(container: &mut ContainerBuilder) -> Result<()> {
    let classes = container.class_registry();
    for (id, _) in container
        .find_tagged_service_ids("sylius.context.cart", false)?
        .iter()
    {
        let definition = container.get_definition(id)?;
        if definition.has_tag("kernel.reset") {
            continue;
        }
        let class = definition.class().unwrap_or_default();
        if classes.is_a(&class, "Symfony\\Contracts\\Service\\ResetInterface") {
            definition.add_tag("kernel.reset", php_array!["method" => "reset"]);
        }
    }
    Ok(())
}
