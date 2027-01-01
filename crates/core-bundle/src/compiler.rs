//! The passes of the bundle.
//!
//! Passes for bundles that no longer exist in Symfony 8
//! (`annotations.reader`, CMF, `FOSOAuthServerBundle`) are not ported.
//!
//! Upstream: sylius/core-bundle DependencyInjection/Compiler

use package_bundle::pass::{Process, add_pass};
use package_bundle::registry::{reference, require, tagged};
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::compiler::PassType;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::{Error, Result};

const ERROR_LISTENER: &str =
    "Sylius\\Bundle\\CoreBundle\\EventListener\\CircularDependencyBreakingErrorListener";

const PASSES: [(&str, Process, i64); 9] = [
    (
        "Sylius\\Bundle\\CoreBundle\\DependencyInjection\\Compiler\\CircularDependencyBreakingErrorListenerPass",
        decorate_error_listener,
        0,
    ),
    (
        "Sylius\\Bundle\\CoreBundle\\DependencyInjection\\Compiler\\RegisterTaxCalculationStrategiesPass",
        register_tax_calculation_strategies,
        0,
    ),
    (
        "Sylius\\Bundle\\CoreBundle\\DependencyInjection\\Compiler\\RegisterUriBasedSectionResolverPass",
        register_section_resolvers,
        0,
    ),
    (
        "Sylius\\Bundle\\CoreBundle\\DependencyInjection\\Compiler\\BackwardsCompatibility\\ResolveShopUserTargetEntityPass",
        resolve_shop_user,
        0,
    ),
    (
        "Sylius\\Bundle\\CoreBundle\\DependencyInjection\\Compiler\\BackwardsCompatibility\\Symfony5AuthenticationManagerPass",
        alias_authentication_manager,
        0,
    ),
    (
        "Sylius\\Bundle\\CoreBundle\\DependencyInjection\\Compiler\\BackwardsCompatibility\\Symfony6PrivateServicesPass",
        publish_services,
        0,
    ),
    (
        "Sylius\\Bundle\\CoreBundle\\DependencyInjection\\Compiler\\TranslatableEntityLocalePass",
        define_locale_assigner,
        0,
    ),
    (
        "Sylius\\Bundle\\CoreBundle\\DependencyInjection\\Compiler\\CheckStatisticsOrdersTotalsProviderTypePass",
        check_orders_totals_providers,
        0,
    ),
    (
        "Sylius\\Bundle\\CoreBundle\\DependencyInjection\\Compiler\\OverrideResourceControllerStateMachinePass",
        define_state_machine,
        -1024,
    ),
];

/// Adds all passes.
pub fn add(container: &mut ContainerBuilder) -> Result<()> {
    for (class, process, priority) in PASSES {
        add_pass(
            container,
            class,
            process,
            PassType::BeforeOptimization,
            priority,
        )?;
    }
    Ok(())
}

/// The listener that shows errors also breaks a circle of exceptions.
fn decorate_error_listener(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has("exception_listener") {
        return Ok(());
    }
    let definition = Definition::new(Some(ERROR_LISTENER), PhpArray::new());
    definition.set_decorated_service(
        Some("exception_listener"),
        None,
        0,
        InvalidBehavior::Exception,
    )?;
    definition.add_argument(reference(format!("{ERROR_LISTENER}.inner")));
    container.set_definition(ERROR_LISTENER, definition)?;
    Ok(())
}

/// Each way to calculate the taxes, and its label.
fn register_tax_calculation_strategies(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has_definition("sylius.registry.tax_calculation_strategy") {
        return Ok(());
    }
    let registry = container.find_definition("sylius.registry.tax_calculation_strategy")?;
    let mut strategies = PhpArray::new();
    for (id, attributes) in tagged(container, "sylius.taxation.calculation_strategy")? {
        require(
            &attributes,
            &["type", "label"],
            "Tagged tax calculation strategies need to have `type` and `label` attributes.",
        )?;
        strategies.insert(
            config::string(config::get(&attributes, "type")).as_str(),
            config::get(&attributes, "label").clone(),
        );
        let priority = to_int(config::get(&attributes, "priority"));
        registry.add_method_call("register", php_array![reference(id), priority], false)?;
    }
    container.set_parameter("sylius.tax_calculation_strategies", strategies)
}

/// The services that find the section (shop, administration) of an
/// address, by priority.
fn register_section_resolvers(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has_definition("sylius.section_resolver.uri_based") {
        return Ok(());
    }
    let mut resolvers = tagged(container, "sylius.uri_based_section_resolver")?;
    resolvers.sort_by_key(|(_, tag)| -to_int(config::get(tag, "priority")));
    let resolvers = PhpArray::list(resolvers.into_iter().map(|(id, _)| reference(id)));
    container
        .get_definition("sylius.section_resolver.uri_based")?
        .set_argument(1, resolvers);
    Ok(())
}

/// An association with a user of the shop component is one with a
/// customer's account.
fn resolve_shop_user(container: &mut ContainerBuilder) -> Result<()> {
    const LISTENER: &str = "doctrine.orm.listeners.resolve_target_entity";
    const PARAMETER: &str = "sylius.model.shop_user.class";
    if !container.has(LISTENER) || !container.has_parameter(PARAMETER) {
        return Ok(());
    }
    let class = container.get_parameter(PARAMETER)?;
    container.find_definition(LISTENER)?.add_method_call(
        "addResolveTargetEntity",
        php_array![
            "Sylius\\Component\\User\\Model\\UserInterface",
            class,
            PhpArray::new(),
        ],
        false,
    )?;
    Ok(())
}

/// The old name of the authentication manager.
fn alias_authentication_manager(container: &mut ContainerBuilder) -> Result<()> {
    if container.has("security.authentication.manager") {
        container.set_alias(
            "security.authentication_manager",
            "security.authentication.manager",
        )?;
    }
    Ok(())
}

/// Services that Sylius takes directly from the container.
fn publish_services(container: &mut ContainerBuilder) -> Result<()> {
    for id in [
        "form.factory",
        "security.authorization_checker",
        "security.csrf.token_manager",
        "security.token_storage",
        "validator",
    ] {
        if container.has_definition(id) {
            let definition = container.get_definition(id)?;
            definition.set_public(true);
            container.set_definition(id, definition)?;
        }
    }
    Ok(())
}

/// The service that gives an entity its locale.
fn define_locale_assigner(container: &mut ContainerBuilder) -> Result<()> {
    let definition = Definition::new(
        Some("Sylius\\Component\\Core\\Translation\\TranslatableEntityLocaleAssigner"),
        PhpArray::new(),
    );
    for id in [
        "sylius.context.locale",
        "sylius.translation_locale_provider",
        "Sylius\\Component\\Core\\Checker\\CLIContextCheckerInterface",
    ] {
        definition.add_argument(reference(id));
    }
    container
        .set_definition("sylius.translatable_entity_locale_assigner", definition)?
        .set_public(true);
    Ok(())
}

/// Each period of the statistics has a service that counts its orders.
fn check_orders_totals_providers(container: &mut ContainerBuilder) -> Result<()> {
    const PARAMETER: &str = "sylius_core.orders_statistics.intervals_map";
    if !container.has_parameter(PARAMETER) {
        return Ok(());
    }
    let intervals = container.get_parameter(PARAMETER)?;
    let mut types = Vec::new();
    for (_, attributes) in tagged(container, "sylius.statistics.orders_totals_provider")? {
        require(
            &attributes,
            &["type"],
            "Tagged orders totals providers need to have `type` attribute.",
        )?;
        types.push(config::string(config::get(&attributes, "type")));
    }
    for (type_, _) in intervals.as_array().into_iter().flatten() {
        let type_ = config::key(type_);
        if !types.contains(&type_) {
            return Err(Error::invalid_argument(format!(
                "There is no orders totals provider for interval type \"{type_}\""
            )));
        }
    }
    Ok(())
}

/// The state machine of the resource controller is the one of the shop.
fn define_state_machine(container: &mut ContainerBuilder) -> Result<()> {
    let definition = container.register(
        "sylius.resource_controller.state_machine",
        Some(
            "Sylius\\Bundle\\CoreBundle\\Resource\\StateMachine\\Controller\\CompositeStateMachine",
        ),
    )?;
    definition.set_public(false);
    definition.add_argument(reference("sylius_abstraction.state_machine"));
    Ok(())
}
