//! The passes of the bundle.
//!
//! Upstream: sylius/payum-bundle DependencyInjection/Compiler

use package_bundle::pass::Process;
use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

/// The passes in the order of the bundle.
pub const PASSES: [(&str, Process); 4] = [
    (
        "Sylius\\Bundle\\PayumBundle\\DependencyInjection\\Compiler\\ConditionalGatewayConfigEncryptionCheckerDecoratorPass",
        decorate_encryption_checker,
    ),
    (
        "Sylius\\Bundle\\PayumBundle\\DependencyInjection\\Compiler\\InjectContainerIntoControllersPass",
        give_container_to_controllers,
    ),
    (
        "Sylius\\Bundle\\PayumBundle\\DependencyInjection\\Compiler\\InjectPaypalHttpClientPass",
        give_http_client_to_paypal,
    ),
    (
        "Sylius\\Bundle\\PayumBundle\\DependencyInjection\\Compiler\\UseTweakedDoctrineStoragePass",
        use_own_storage,
    ),
];

const CONTROLLERS: [&str; 7] = [
    "Payum\\Bundle\\PayumBundle\\Controller\\AuthorizeController",
    "Payum\\Bundle\\PayumBundle\\Controller\\CancelController",
    "Payum\\Bundle\\PayumBundle\\Controller\\CaptureController",
    "Payum\\Bundle\\PayumBundle\\Controller\\NotifyController",
    "Payum\\Bundle\\PayumBundle\\Controller\\PayoutController",
    "Payum\\Bundle\\PayumBundle\\Controller\\RefundController",
    "Payum\\Bundle\\PayumBundle\\Controller\\SyncController",
];

/// A gateway of Payum is encrypted by Payum itself.
fn decorate_encryption_checker(container: &mut ContainerBuilder) -> Result<()> {
    const CHECKER: &str = "sylius.checker.gateway_config_encryption";
    if !container.has(CHECKER) {
        return Ok(());
    }
    let definition = container.register(
        "sylius_payum.checker.gateway_config_encryption",
        Some("Sylius\\Bundle\\PayumBundle\\Checker\\GatewayConfigEncryptionChecker"),
    )?;
    definition.set_decorated_service(Some(CHECKER), None, 0, InvalidBehavior::Exception)?;
    definition.add_argument(reference(".inner"));
    Ok(())
}

/// The controllers of Payum take their services from the container.
fn give_container_to_controllers(container: &mut ContainerBuilder) -> Result<()> {
    for class in CONTROLLERS {
        let definition = if container.has(class) {
            container.find_definition(class)?
        } else {
            container.set_definition(class, Definition::new(Some(class), PhpArray::new()))?
        };
        definition.add_method_call(
            "setContainer",
            php_array![reference("service_container")],
            false,
        )?;
        definition.set_public(true);
    }
    Ok(())
}

/// `PayPal` Express is called with the HTTP client of the shop.
fn give_http_client_to_paypal(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has("payum.builder") {
        return Ok(());
    }
    container
        .find_definition("payum.builder")?
        .add_method_call(
            "addGatewayFactoryConfig",
            php_array![
                "paypal_express_checkout",
                php_array!["payum.http_client" => reference("sylius_payum.http_client")],
            ],
            false,
        )?;
    Ok(())
}

/// The storage of the shop replaces the one of Payum.
fn use_own_storage(container: &mut ContainerBuilder) -> Result<()> {
    container.set_parameter(
        "payum.storage.doctrine.orm.class",
        "Sylius\\Bundle\\PayumBundle\\Storage\\DoctrineStorage",
    )
}
