//! The compiler passes of the bundle.
//!
//! Upstream: sylius/resource-bundle src/Bundle/DependencyInjection/Compiler/*.php,
//! src/Component/src/Symfony/DependencyInjection/Compiler/*.php

use package_bundle::pass::Process;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::{Error, Result};
use symfony_dependency_injection::id_map::IdMap;
use symfony_dependency_injection::reference::Reference;

use crate::metadata::Metadata;

const RESOURCES: &str = "sylius.resources";
const RESOURCE: &str = "Sylius\\Resource\\Model\\ResourceInterface";
const CONTROLLER: &str = "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController";
const STATE_MACHINE: &str = "sylius.resource_controller.state_machine";

/// The passes with the default priority, in the order of `build()`.
pub(crate) const PASSES: [(&str, Process); 14] = [
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\CsrfTokenManagerPass",
        make_csrf_manager_public,
    ),
    (
        "Sylius\\Resource\\Symfony\\DependencyInjection\\Compiler\\DisableMetadataCachePass",
        disable_metadata_cache,
    ),
    (
        "Sylius\\Resource\\Symfony\\DependencyInjection\\Compiler\\FallbackToKernelDefaultLocalePass",
        use_kernel_locale,
    ),
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\DoctrineContainerRepositoryFactoryPass",
        set_generic_entities,
    ),
    (
        "Sylius\\Resource\\Symfony\\DependencyInjection\\Compiler\\MetadataMutatorPass",
        add_mutators,
    ),
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\RegisterFormBuilderPass",
        register_form_builders,
    ),
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\RegisterFqcnControllersPass",
        register_controllers_by_class,
    ),
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\RegisterResourceRepositoryPass",
        register_repositories,
    ),
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\RegisterResourcesPass",
        register_resources,
    ),
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\RegisterStateMachinePass",
        register_state_machine,
    ),
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\RegisterResourceStateMachinePass",
        register_resource_state_machines,
    ),
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\UnregisterFosRestDefinitionsPass",
        unregister_fos_rest,
    ),
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\UnregisterHateoasDefinitionsPass",
        unregister_hateoas,
    ),
    (
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\TwigPass",
        make_twig_public,
    ),
];

/// The class of [`resolve_target_entities`].
pub(crate) const TARGET_ENTITIES_PASS: &str = "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\DoctrineTargetEntitiesResolverPass";

/// `new Reference($id)`.
fn reference(id: impl Into<String>) -> Value {
    Value::from(Reference::new(id))
}

/// The parameter `sylius.resources`, when there is one.
fn resources(container: &ContainerBuilder) -> Result<Option<PhpArray>> {
    if !container.has_parameter(RESOURCES) {
        return Ok(None);
    }
    Ok(container.get_parameter(RESOURCES)?.as_array().cloned())
}

fn metadata(alias: &str, configuration: &Value) -> Result<Metadata> {
    let configuration = configuration.as_array().cloned().unwrap_or_default();
    Metadata::from_alias_and_configuration(alias, configuration)
}

/// The composite service `composite` gets each service with the tag `tag`
/// by its method `method`, and is the service `id` when there is no other
/// (`PrioritizedCompositeServicePass`).
pub fn add_to_composite(
    container: &mut ContainerBuilder,
    id: &str,
    composite: &str,
    tag: &str,
    method: &str,
) -> Result<()> {
    if !container.has(composite) {
        return Ok(());
    }
    let definition = container.find_definition(composite)?;
    for (service, tags) in container.find_tagged_service_ids(tag, false)?.iter() {
        for attributes in tags.values() {
            let priority = match config::at(attributes, "priority") {
                Value::Null => Value::from(0),
                priority => priority.clone(),
            };
            definition.add_method_call(method, php_array![reference(service), priority], false)?;
        }
    }
    if !container.has(id) {
        container.set_alias(id, composite)?.set_public(true);
    }
    Ok(())
}

fn make_csrf_manager_public(container: &mut ContainerBuilder) -> Result<()> {
    if container.has_definition("security.csrf.token_manager") {
        container
            .get_definition("security.csrf.token_manager")?
            .set_public(true);
    }
    Ok(())
}

fn make_twig_public(container: &mut ContainerBuilder) -> Result<()> {
    if container.has_definition("twig") {
        container.get_definition("twig")?.set_public(true);
    }
    Ok(())
}

fn disable_metadata_cache(container: &mut ContainerBuilder) -> Result<()> {
    if container.has_parameter("kernel.debug")
        && container.get_parameter("kernel.debug")?.is_truthy()
    {
        container.remove_definition("sylius.resource_metadata_collection.factory.cached");
        container.remove_definition("sylius.metadata.resource_class_list.cached");
    }
    Ok(())
}

fn use_kernel_locale(container: &mut ContainerBuilder) -> Result<()> {
    if container.has_parameter("locale") || !container.has_parameter("kernel.default_locale") {
        return Ok(());
    }
    let locale = container.get_parameter("kernel.default_locale")?;
    if container.has_definition("sylius.resource_controller.flash_helper") {
        container
            .get_definition("sylius.resource_controller.flash_helper")?
            .replace_argument(2, locale.clone())?;
    }
    if container.has_definition("sylius.translation_locale_provider.immutable") {
        container
            .get_definition("sylius.translation_locale_provider.immutable")?
            .replace_argument(0, PhpArray::list([locale.clone()]))?
            .replace_argument(1, locale)?;
    }
    Ok(())
}

fn set_generic_entities(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has_parameter(crate::driver::GENERIC_ENTITIES) {
        container.set_parameter(crate::driver::GENERIC_ENTITIES, PhpArray::new())?;
    }
    Ok(())
}

fn add_mutators(container: &mut ContainerBuilder) -> Result<()> {
    for (kind, attribute) in [
        ("resource", "resourceClass"),
        ("operation", "operationName"),
    ] {
        let id = format!("sylius.metadata.mutator_collection.{kind}");
        if !container.has_definition(&id) {
            continue;
        }
        let definition = container.get_definition(&id)?;
        let tag = format!("sylius.{kind}_mutator");
        for (service, tags) in container.find_tagged_service_ids(&tag, false)?.iter() {
            for attributes in tags.values() {
                let target = config::at(attributes, attribute).clone();
                definition.add_method_call("add", php_array![target, reference(service)], false)?;
            }
        }
    }
    Ok(())
}

fn register_form_builders(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has_definition("sylius.registry.form_builder") {
        return Ok(());
    }
    let registry = container.find_definition("sylius.registry.form_builder")?;
    let tagged =
        container.find_tagged_service_ids("sylius.default_resource_form.builder", false)?;
    for (service, tags) in tagged.iter() {
        for attributes in tags.values() {
            let type_ = config::at(attributes, "type");
            if *type_ == Value::Null {
                return Err(Error::invalid_argument(
                    "Tagged grid drivers needs to have \"type\" attribute.",
                ));
            }
            let arguments = php_array![type_.clone(), reference(service)];
            registry.add_method_call("register", arguments, false)?;
        }
    }
    Ok(())
}

/// `validateSyliusResource($class)`.
fn validate_resource(classes: &ClassRegistry, class: &str) -> Result<()> {
    if classes.is_a(class, RESOURCE) {
        return Ok(());
    }
    Err(Error::invalid_argument(format!(
        "Class \"{class}\" must implement \"{RESOURCE}\" to be registered as a Sylius resource."
    )))
}

fn register_controllers_by_class(container: &mut ContainerBuilder) -> Result<()> {
    let classes = container.class_registry();
    for (alias, configuration) in &resources(container)?.unwrap_or_default() {
        let metadata = metadata(&config::key(alias), configuration)?;
        let Some(controller) = metadata.class("controller") else {
            continue;
        };
        validate_resource(&classes, &metadata.class("model").unwrap_or_default())?;
        if controller != CONTROLLER {
            let definition = container.get_definition(&metadata.service_id("controller"))?;
            container.set_definition(&controller, definition)?;
        }
    }
    Ok(())
}

fn register_repositories(container: &mut ContainerBuilder) -> Result<()> {
    let Some(resources) = resources(container)? else {
        return Ok(());
    };
    if !container.has("sylius.registry.resource_repository") {
        return Ok(());
    }
    let registry = container.find_definition("sylius.registry.resource_repository")?;
    for (alias, configuration) in &resources {
        let alias = config::key(alias);
        let repository = metadata(&alias, configuration)?.service_id("repository");
        if container.has(&repository) {
            registry.add_method_call(
                "register",
                php_array![alias, reference(repository)],
                false,
            )?;
        }
    }
    Ok(())
}

fn register_resources(container: &mut ContainerBuilder) -> Result<()> {
    let Some(resources) = resources(container)? else {
        return Ok(());
    };
    if !container.has("sylius.resource_registry") {
        return Ok(());
    }
    let classes = container.class_registry();
    let registry = container.find_definition("sylius.resource_registry")?;
    for (alias, configuration) in &resources {
        let model = config::string(config::at(config::at(configuration, "classes"), "model"));
        validate_resource(&classes, &model)?;
        registry.add_method_call(
            "addFromAliasAndConfiguration",
            php_array![config::key(alias), configuration.clone()],
            false,
        )?;
    }
    Ok(())
}

/// A state machine that uses the Workflow component.
fn register_workflow(container: &mut ContainerBuilder, id: &str) -> Result<()> {
    container
        .register(
            id,
            Some("Sylius\\Bundle\\ResourceBundle\\Controller\\Workflow"),
        )?
        .set_public(false)
        .add_argument(reference("workflow.registry"));
    Ok(())
}

fn register_state_machine(container: &mut ContainerBuilder) -> Result<()> {
    let settings = container.get_parameter("sylius.resource.settings")?;
    let component = config::at(&settings, "state_machine_component");
    container.set_parameter("sylius.state_machine_component.default", Value::Null)?;
    let is_enabled = container.has("workflow.registry");
    if is_enabled {
        register_workflow(
            container,
            "sylius.resource_controller.state_machine.symfony",
        )?;
    }
    let component = match component {
        Value::Null if is_enabled => "symfony".to_owned(),
        Value::Null => return Ok(()),
        component => config::string(component),
    };
    match component.as_str() {
        "symfony" if is_enabled => {}
        "symfony" => {
            return Err(config::php_logic(
                "You can not use \"Symfony\" for your state machine if it is not enabled on framework bundle.",
            ));
        }
        "winzou" => {
            return Err(config::php_logic(
                "You can not use \"Winzou\" for your state machine if it is not available. Try running \"composer require winzou/state-machine-bundle\".",
            ));
        }
        _ => return Ok(()),
    }
    container.set_parameter("sylius.state_machine_component.default", "symfony")?;
    register_workflow(container, STATE_MACHINE)?;
    container.set_alias(
        "sylius.state_machine.operation.default",
        "sylius.state_machine.operation.symfony",
    )?;
    Ok(())
}

fn register_resource_state_machines(container: &mut ContainerBuilder) -> Result<()> {
    for (alias, configuration) in &resources(container)?.unwrap_or_default() {
        let id =
            metadata(&config::key(alias), configuration)?.service_id("controller_state_machine");
        let component = config::at(configuration, "state_machine_component");
        let state_machine = if *component == Value::Null {
            STATE_MACHINE.to_owned()
        } else {
            let component = config::string(component);
            let specific = format!("{STATE_MACHINE}.{component}");
            if !container.has_definition(&specific) {
                return Err(config::php_logic(format!(
                    "State machine \"{component}\" is not available."
                )));
            }
            specific
        };
        container.set_alias(&id, state_machine.as_str())?;
    }
    Ok(())
}

/// The bundle `class` is in the kernel.
fn has_bundle(container: &ContainerBuilder, class: &str) -> Result<bool> {
    let bundles = container.get_parameter("kernel.bundles")?;
    Ok(bundles.as_array().is_some_and(|bundles| {
        bundles
            .values()
            .any(|bundle| config::string(bundle) == class)
    }))
}

fn unregister_fos_rest(container: &mut ContainerBuilder) -> Result<()> {
    if !has_bundle(container, "FOS\\RestBundle\\FOSRestBundle")? {
        container.remove_definition("sylius.resource_controller.view_handler");
    }
    Ok(())
}

fn unregister_hateoas(container: &mut ContainerBuilder) -> Result<()> {
    if !has_bundle(
        container,
        "Bazinga\\Bundle\\HateoasBundle\\BazingaHateoasBundle",
    )? {
        container.remove_definition("sylius.resource_controller.pagerfanta_representation_factory");
    }
    Ok(())
}

/// The model of a resource.
fn model(alias: &str, configuration: &Value) -> Result<String> {
    match config::at(config::at(configuration, "classes"), "model") {
        Value::Null => Err(Error::invalid_argument(format!(
            "Could not get model class from resource \"{alias}\"."
        ))),
        model => Ok(config::string(model)),
    }
}

/// `TargetEntitiesResolver::resolve()`: the interfaces that only one model
/// implements, and the configured ones, with their models.
fn target_entities(classes: &ClassRegistry, resources: &PhpArray) -> Result<IdMap<String>> {
    let mut models: IdMap<Vec<String>> = IdMap::new();
    for (alias, configuration) in resources {
        let model = model(&config::key(alias), configuration)?;
        let interfaces = classes
            .class(&model)
            .map(|class| classes.interface_names(&class));
        for interface in interfaces.unwrap_or_default() {
            if interface == RESOURCE {
                continue;
            }
            let known = models.get_or_insert_with(&interface, Vec::new);
            if !known.contains(&model) {
                known.push(model.clone());
            }
        }
    }
    let mut targets = IdMap::new();
    for (interface, models) in models.iter() {
        if let [model] = models.as_slice() {
            targets.insert(interface, model.clone());
        }
    }
    for (alias, configuration) in resources {
        let interface = config::at(config::at(configuration, "classes"), "interface");
        if *interface != Value::Null {
            targets.insert(
                &config::string(interface),
                model(&config::key(alias), configuration)?,
            );
        }
    }
    Ok(targets)
}

/// `DoctrineTargetEntitiesResolverPass::process()`.
pub(crate) fn resolve_target_entities(container: &mut ContainerBuilder) -> Result<()> {
    const LISTENER: &str = "doctrine.orm.listeners.resolve_target_entity";
    let Some(resources) = resources(container)? else {
        return Ok(());
    };
    if !container.has(LISTENER) {
        return Ok(());
    }
    let listener = container.find_definition(LISTENER)?;
    for (interface, model) in target_entities(&container.class_registry(), &resources)?.iter() {
        listener.add_method_call(
            "addResolveTargetEntity",
            php_array![interface, model.as_str(), PhpArray::new()],
            false,
        )?;
    }
    if !listener.has_tag("doctrine.event_listener") {
        for event in ["loadClassMetadata", "onClassMetadataNotFound"] {
            listener.add_tag("doctrine.event_listener", php_array!["event" => event]);
        }
    }
    Ok(())
}
