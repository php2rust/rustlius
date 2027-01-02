//! Port of sylius/payment-bundle: payments, payment methods and payment requests.
//!
//! Upstream: sylius/payment-bundle

pub mod action;
pub mod announcer;
pub mod canceller;
pub mod checker;
pub mod command;
pub mod command_handler;
pub mod command_provider;
mod configuration;
mod constants;
pub mod doctrine;
pub mod event_listener;
pub mod exception;
pub mod form;
pub mod generator;
pub mod listener;
pub mod normalizer;
pub mod object_type;
pub mod processor;
pub mod provider;
mod resources;
pub mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::pass::add_passes;
use package_bundle::registry::{ResolverRegistry, require, tagged};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

const ALIAS: &str = "sylius_payment";

/// Gives the classes of the services their constructors.
pub fn register_classes(classes: &mut ClassRegistry) {
    object_type::register_class(classes);
}

/// The bundle of sylius/payment-bundle.
#[derive(Debug)]
pub struct SyliusPaymentBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusPaymentBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\PaymentBundle\\SyliusPaymentBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\PaymentBundle\\DependencyInjection\\SyliusPaymentExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/PaymentBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        action::declare();
        form::declare();
        validator::declare();
        generator::declare();
        provider::declare();
        processor::declare();
        normalizer::declare();
        exception::declare();
        command_provider::declare();
        command_handler::declare();
        command::declare();
        announcer::declare();
        listener::declare();
        event_listener::declare();
        doctrine::declare();
        checker::declare();
        canceller::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Payment\\Model")?;
        add_passes(
            container,
            &[
                (
                    "Sylius\\Bundle\\PaymentBundle\\DependencyInjection\\Compiler\\RegisterPaymentMethodsResolversPass",
                    register_resolvers,
                ),
                (
                    "Sylius\\Bundle\\PaymentBundle\\DependencyInjection\\Compiler\\RegisterGatewayConfigTypePass",
                    register_gateways,
                ),
            ],
        )?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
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
        services.container().set_parameter(
            "sylius.payment_gateways",
            config::get(config, "gateways").clone(),
        )?;
        services.container().set_parameter(
            "sylius.gateway_config.validation_groups",
            config::at(config::get(config, "gateway_config"), "validation_groups").clone(),
        )?;
        services.container().set_parameter(
            "sylius.payment_request.states_to_be_cancelled_when_payment_method_changed",
            config::at(
                config::get(config, "payment_request"),
                "states_to_be_cancelled_when_payment_method_changed",
            )
            .clone(),
        )?;
        configure_encryption(&config::array(config, "encryption"), services)?;
        autoconfigure(&mut services.container());
        Ok(())
    }
}

/// The tag of each attribute of a service.
fn autoconfigure(container: &mut ContainerBuilder) {
    tag_attribute(
        container,
        "Sylius\\Bundle\\PaymentBundle\\Attribute\\AsGatewayConfigurationType",
        "sylius.gateway_configuration_type",
        vec![
            TagValue::new("type", 0, Value::Null),
            TagValue::new("label", 1, Value::Null),
            TagValue::new("priority", 2, 0),
        ],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\PaymentBundle\\Attribute\\AsPaymentMethodsResolver",
        "sylius.payment_method_resolver",
        vec![
            TagValue::new("type", 0, Value::Null),
            TagValue::new("label", 1, Value::Null),
            TagValue::new("priority", 2, 0),
        ],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\PaymentBundle\\Attribute\\AsNotifyPaymentProvider",
        "sylius.payment_request.payment_notify_provider",
        vec![TagValue::new("priority", 0, 0)],
    );
}

/// The parameters and services that encrypt the data of a gateway.
fn configure_encryption(config: &PhpArray, services: &Services<'_>) -> Result<()> {
    services.container().set_parameter(
        "sylius.encryption.enabled",
        config::get(config, "enabled").clone(),
    )?;
    if !config::truthy(config, "enabled") {
        return services
            .container()
            .set_parameter("sylius.encryption.disabled_for_factories", Value::Null);
    }
    services.container().set_parameter(
        "sylius.encryption.strict_mode",
        config::get(config, "strict_mode").clone(),
    )?;
    services.container().set_parameter(
        "sylius.encryption.allowed_classes",
        config::get(config, "allowed_classes").clone(),
    )?;
    services.container().set_parameter(
        "sylius.encryption.disabled_for_factories",
        config::get(config, "disabled_for_factories").clone(),
    )?;
    services.load("services/encryption/encryption")
}

/// The forms of the gateways; the parameter has their labels by priority.
fn register_gateways(container: &mut ContainerBuilder) -> Result<()> {
    const FORMS: &str = "sylius.form_registry.payment_gateway_config";
    if !container.has(FORMS) {
        return Ok(());
    }
    let forms = container.find_definition(FORMS)?;
    let mut gateways = vec![(
        0,
        "offline".to_owned(),
        Value::from("sylius.gateway_factory.offline"),
    )];
    for (id, attributes) in tagged(container, "sylius.gateway_configuration_type")? {
        require(
            &attributes,
            &["type", "label"],
            "Tagged gateway configuration type needs to have `type` and `label` attributes.",
        )?;
        let type_ = config::get(&attributes, "type");
        gateways.push((
            to_int(config::get(&attributes, "priority")),
            config::string(type_),
            config::get(&attributes, "label").clone(),
        ));
        let class = container
            .get_definition(&id)?
            .class()
            .map_or(Value::Null, Value::from);
        forms.add_method_call(
            "add",
            php_array!["gateway_config", type_.clone(), class],
            false,
        )?;
    }
    gateways.sort_by_key(|(priority, ..)| std::cmp::Reverse(*priority));
    let mut labels = PhpArray::new();
    for (_, type_, label) in gateways {
        labels.insert(type_.as_str(), label);
    }
    container.set_parameter("sylius.gateway_factories", labels)
}

/// The services that find the payment methods.
fn register_resolvers(container: &mut ContainerBuilder) -> Result<()> {
    ResolverRegistry {
        registry: "sylius.registry.payment_methods_resolver",
        tag: "sylius.payment_method_resolver",
        message: "Tagged payment methods resolvers need to have `type` and `label` attributes.",
        parameter: "sylius.payment_method_resolvers",
    }
    .fill(container)
}
