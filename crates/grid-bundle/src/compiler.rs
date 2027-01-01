//! The compiler passes of the bundle.
//!
//! Upstream: sylius/grid-bundle
//! src/Bundle/DependencyInjection/Compiler/

use std::cmp::Reverse;

use package_bundle::autoconfiguration::given;
use package_bundle::pass::Process;
use package_bundle::registry::{reference, static_value, tagged};
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::class_metadata::AttributeMetadata;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::{Error, Result};

pub const FIELD_TAG: &str = "sylius.grid_field";
pub const FILTER_TAG: &str = "sylius.grid_filter";
pub const GRID_TAG: &str = "sylius.grid";
pub const INVOKABLE_TAG: &str = "sylius.invokable_grid";
pub const MUTATOR_TAG: &str = "sylius.grid_mutator";
const DRIVER_TAG: &str = "sylius.grid_driver";

/// The passes in their order.
pub const PASSES: [(&str, Process); 8] = [
    (
        "Sylius\\Bundle\\GridBundle\\DependencyInjection\\Compiler\\RegisterDriversPass",
        register_drivers,
    ),
    (
        "Sylius\\Bundle\\GridBundle\\DependencyInjection\\Compiler\\RegisterFiltersPass",
        register_filters,
    ),
    (
        "Sylius\\Bundle\\GridBundle\\DependencyInjection\\Compiler\\RegisterFieldTypesPass",
        register_field_types,
    ),
    (
        "Sylius\\Bundle\\GridBundle\\DependencyInjection\\Compiler\\RegisterStubCommandsPass",
        register_stub_commands,
    ),
    (
        "Sylius\\Bundle\\GridBundle\\DependencyInjection\\Compiler\\RegisterTimezoneParameterPass",
        register_timezone,
    ),
    (
        "Sylius\\Bundle\\GridBundle\\DependencyInjection\\Compiler\\ValidateConfiguredGridDriversPass",
        validate_drivers,
    ),
    (
        "Sylius\\Bundle\\GridBundle\\DependencyInjection\\Compiler\\InvokableGridPass",
        register_invokable_grids,
    ),
    (
        "Sylius\\Bundle\\GridBundle\\DependencyInjection\\Compiler\\GridMutatorPass",
        register_mutators,
    ),
];

/// Registers each service with `tag` by the attribute `key` of its tag.
fn register(
    container: &mut ContainerBuilder,
    registry: &str,
    tag: &str,
    key: &str,
    kind: &str,
) -> Result<()> {
    if !container.has_definition(registry) {
        return Ok(());
    }
    let registry = container.get_definition(registry)?;
    for (id, attributes) in tagged(container, tag)? {
        if !config::isset(&attributes, key) {
            return Err(Error::invalid_argument(format!(
                "Tagged grid {kind} needs to have `{key}` attribute."
            )));
        }
        let name = config::get(&attributes, key).clone();
        registry.add_method_call("register", php_array![name, reference(id)], false)?;
    }
    Ok(())
}

fn register_drivers(container: &mut ContainerBuilder) -> Result<()> {
    register(
        container,
        "sylius.registry.grid_driver",
        DRIVER_TAG,
        "alias",
        "drivers",
    )
}

fn register_field_types(container: &mut ContainerBuilder) -> Result<()> {
    register(
        container,
        "sylius.registry.grid_field",
        FIELD_TAG,
        "type",
        "fields",
    )
}

fn register_filters(container: &mut ContainerBuilder) -> Result<()> {
    const REGISTRY: &str = "sylius.registry.grid_filter";
    const FORMS: &str = "sylius.form_registry.grid_filter";
    const TYPE_AWARE: &str = "Sylius\\Component\\Grid\\Filtering\\TypeAwareFilterInterface";
    const FORM_AWARE: &str = "Sylius\\Component\\Grid\\Filtering\\FormTypeAwareFilterInterface";
    if !container.has_definition(REGISTRY) || !container.has_definition(FORMS) {
        return Ok(());
    }
    let registry = container.get_definition(REGISTRY)?;
    let forms = container.get_definition(FORMS)?;
    for (id, attributes) in tagged(container, FILTER_TAG)? {
        let class = container.get_definition(&id)?.class().unwrap_or_default();
        let value = |interface: &str, method: &str, name: &str| {
            static_value(container, &class, interface, method)
                .or_else(|| {
                    config::isset(&attributes, name)
                        .then(|| config::get(&attributes, name).clone())
                })
                .ok_or_else(|| {
                    Error::invalid_argument(format!(
                        "Tagged grid filters needs to have \"{name}\" attribute or implements \"{interface}\"."
                    ))
                })
        };
        let type_ = value(TYPE_AWARE, "getType", "type")?;
        let form_type = value(FORM_AWARE, "getFormType", "form_type")?;
        registry.add_method_call(
            "register",
            php_array![type_.clone(), reference(id.clone())],
            false,
        )?;
        forms.add_method_call(
            "add",
            php_array![type_.clone(), "default", form_type],
            false,
        )?;
        if config::isset(&attributes, "template") {
            add_filter_template(container, &type_, config::get(&attributes, "template"))?;
        }
    }
    Ok(())
}

/// `registerFilterTemplate()`.
fn add_filter_template(
    container: &mut ContainerBuilder,
    type_: &Value,
    template: &Value,
) -> Result<()> {
    const PARAMETER: &str = "sylius.grid.templates.filter";
    let mut templates = if container.has_parameter(PARAMETER) {
        let templates = container.get_parameter(PARAMETER)?;
        templates.as_array().cloned().unwrap_or_default()
    } else {
        PhpArray::new()
    };
    templates.insert(config::string(type_).as_str(), template.clone());
    container.set_parameter(PARAMETER, templates)
}

/// `RegisterStubCommandsPass`: the command that makes a grid needs the
/// maker bundle.
fn register_stub_commands(container: &mut ContainerBuilder) -> Result<()> {
    const COMMAND: &str = "Sylius\\Bundle\\GridBundle\\Command\\StubMakeGrid";
    let bundles = container.get_parameter("kernel.bundles")?;
    let has_maker = bundles.as_array().is_some_and(|bundles| {
        bundles
            .values()
            .any(|class| config::string(class) == "Symfony\\Bundle\\MakerBundle\\MakerBundle")
    });
    if !has_maker {
        container
            .register(COMMAND, Some(COMMAND))?
            .add_tag("console.command", PhpArray::new());
        container.remove_definition("sylius.grid.maker");
        container.remove_alias("Sylius\\Bundle\\GridBundle\\Maker\\MakeGrid");
    }
    Ok(())
}

fn register_timezone(container: &mut ContainerBuilder) -> Result<()> {
    const PARAMETER: &str = "sylius_grid.timezone";
    if container.has_parameter(PARAMETER) {
        return Ok(());
    }
    container.set_parameter(PARAMETER, Value::Null)
}

fn validate_drivers(container: &mut ContainerBuilder) -> Result<()> {
    const GRIDS: &str = "sylius.grids_definitions";
    if !container.has_parameter(GRIDS) {
        return Ok(());
    }
    let drivers: Vec<_> = tagged(container, DRIVER_TAG)?
        .iter()
        .filter_map(|(_, attributes)| config::opt_string(attributes, "alias"))
        .collect();
    let grids = container.get_parameter(GRIDS)?;
    for (name, grid) in grids.as_array().into_iter().flatten() {
        let Value::String(driver) = config::at(config::at(grid, "driver"), "name") else {
            continue;
        };
        let driver = config::string(&Value::String(driver.clone()));
        if !drivers.contains(&driver) {
            let drivers = if drivers.is_empty() {
                "none".to_owned()
            } else {
                drivers.join(", ")
            };
            return Err(Error::invalid_argument(format!(
                "Grid \"{}\" uses driver \"{driver}\" which is not registered. Available drivers are: {drivers}",
                config::key(name)
            )));
        }
    }
    Ok(())
}

fn register_invokable_grids(container: &mut ContainerBuilder) -> Result<()> {
    const ATTRIBUTE: &str = "Sylius\\Component\\Grid\\Attribute\\AsGrid";
    container.find_tagged_service_ids(INVOKABLE_TAG, true)?;
    for (id, attributes) in tagged(container, INVOKABLE_TAG)? {
        let class = container.find_definition(&id)?.class();
        let attribute = class
            .as_deref()
            .and_then(|class| container.class_registry().class(class))
            .and_then(|class| {
                let attributes = &class.attributes;
                attributes
                    .iter()
                    .find(|attribute| attribute.class == ATTRIBUTE)
                    .cloned()
            })
            .unwrap_or_else(|| AttributeMetadata {
                class: ATTRIBUTE.to_owned(),
                arguments: PhpArray::new(),
            });
        let value = |position: i64, name: &str| {
            if config::isset(&attributes, name) {
                config::get(&attributes, name).clone()
            } else {
                given(&attribute, position, name)
            }
        };
        let class = class.map_or(Value::Null, Value::from);
        let mut name = value(1, "name");
        if name.is_null() {
            name = class.clone();
        }
        container
            .register(
                &format!(".sylius.grid.{id}"),
                Some("Sylius\\Bundle\\GridBundle\\Grid\\InvokableGrid"),
            )?
            .set_arguments(php_array![
                reference(id),
                name.clone(),
                class.clone(),
                value(0, "resourceClass"),
                value(2, "buildMethod"),
                value(3, "provider"),
            ])
            .add_tag(GRID_TAG, php_array!["name" => name])
            .add_tag(GRID_TAG, php_array!["name" => class]);
    }
    Ok(())
}

fn register_mutators(container: &mut ContainerBuilder) -> Result<()> {
    const COLLECTION: &str = "sylius.grid.mutator_collection";
    if !container.has_definition(COLLECTION) {
        return Ok(());
    }
    let collection = container.get_definition(COLLECTION)?;
    let mut mutators = tagged(container, MUTATOR_TAG)?;
    mutators.sort_by_key(|(_, attributes)| Reverse(to_int(config::get(attributes, "priority"))));
    for (id, attributes) in mutators {
        if !config::isset(&attributes, "grid") {
            return Err(Error::logic(
                "The \"sylius.grid_mutator\" tag should have a \"grid\" attribute",
            ));
        }
        let grid = config::get(&attributes, "grid").clone();
        collection.add_method_call("add", php_array![grid, reference(id)], false)?;
    }
    Ok(())
}
