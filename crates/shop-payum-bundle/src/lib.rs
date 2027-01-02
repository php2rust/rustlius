//! Port of sylius/payum-bundle: payments of the shop with Payum.
//!
//! Upstream: sylius/payum-bundle

pub mod action;
pub mod checker;
pub mod client;
mod compiler;
pub mod exception;
pub mod extension;
pub mod factory;
pub mod form;
pub mod http_client;
pub mod model;
pub mod order_pay;
pub mod payment_request;
pub mod provider;
pub mod request;
mod resources;
mod routing;
pub mod storage;

use std::sync::Once;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use resource_bundle::resource_node::{add_driver, add_resources_section};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::resources::RESOURCES;

/// Registers the classes of the models, and those that they need.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        payment::declare();
        payum::declare();
        payum_offline::declare();
        model::declare();
        checker::declare();
        routing::declare();
        form::declare();
        action::declare();
        client::declare();
        exception::declare();
        extension::declare();
        factory::declare();
        http_client::declare();
        order_pay::declare();
        payment_request::declare();
        provider::declare();
        request::declare();
        storage::declare();
    });
}

const ALIAS: &str = "sylius_payum";

/// The bundle of sylius/payum-bundle.
#[derive(Debug)]
pub struct SyliusPayumBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusPayumBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\PayumBundle\\SyliusPayumBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\PayumBundle\\DependencyInjection\\SyliusPayumExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/PayumBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Bundle\\PayumBundle\\Model")?;
        add_passes(container, &compiler::PASSES)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new(ALIAS)?;
        let root = tree.get_root_node().add_defaults_if_not_set().children();
        add_driver(&root)?;
        let template = root
            .array_node("template", None)?
            .add_defaults_if_not_set()
            .children();
        template
            .scalar_node("layout")?
            .default_value("@SyliusPayum/layout.html.twig")?;
        template
            .scalar_node("obtain_credit_card")?
            .default_value("@SyliusPayum/Action/obtainCreditCard.html.twig")?;
        add_resources_section(&root, &RESOURCES)?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        register_resources(
            ALIAS,
            "sylius",
            config,
            &config::array(config, "resources"),
            &mut services.container(),
        )?;
        services.load("services")?;
        if services.has_bundle("SyliusShopBundle")? {
            services.load("services/integrations/sylius_shop")?;
        }
        let template = config::array(config, "template");
        for name in ["layout", "obtain_credit_card"] {
            services.container().set_parameter(
                &format!("payum.template.{name}"),
                config::get(&template, name).clone(),
            )?;
        }
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        prepend_gateways(&mut services.container());
        Some(Ok(()))
    }
}

/// The gateways of Payum are payment gateways of the shop, and their
/// configuration is not encrypted.
fn prepend_gateways(container: &mut ContainerBuilder) {
    if !container.has_extension("sylius_payment") {
        return;
    }
    let mut gateways = PhpArray::new();
    let mut factories = Vec::new();
    for config in container.get_extension_config("payum") {
        let Some(config) = config.as_array() else {
            continue;
        };
        for (key, gateway) in &config::array(config, "gateways") {
            let service = format!("sylius.payum_gateway.{}", config::key(key));
            gateways.insert(key.clone(), Value::from(service));
            factories.push(config::at(gateway, "factory").clone());
        }
    }
    // `array_filter()` keeps the keys.
    let mut named = PhpArray::new();
    for (index, factory) in (0_i64..).zip(factories) {
        if factory.is_truthy() {
            named.insert(index, factory);
        }
    }
    container.prepend_extension_config("sylius_payment", php_array!["gateways" => gateways]);
    container.prepend_extension_config(
        "sylius_payment",
        php_array!["encryption" => php_array!["disabled_for_factories" => named]],
    );
}
