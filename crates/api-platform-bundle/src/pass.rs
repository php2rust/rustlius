//! The compiler passes.
//!
//! The passes of the parts that are not ported are left out. The
//! attributes `#[ApiOperation]` and `#[ApiFilter]` of the classes are
//! not read here.
//!
//! Upstream: api-platform/symfony Bundle/DependencyInjection/Compiler

use package_bundle::pass::{Process, add_pass};
use package_bundle::registry::{reference, tagged};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::compiler::PassType;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;
use symfony_deprecation_contracts::trigger_deprecation;

/// The resource of an error.
pub const ERROR: &str = "ApiPlatform\\State\\ApiResource\\Error";
/// The resource of a validation error.
pub const VALIDATION_EXCEPTION: &str = "ApiPlatform\\Validator\\Exception\\ValidationException";

const ATTRIBUTE_LOADER: &str = "Symfony\\Component\\Serializer\\Mapping\\Loader\\AttributeLoader";
const DENORMALIZER: &str = "Symfony\\Component\\Serializer\\Normalizer\\DenormalizerInterface";
const NAME_CONVERTER: &str =
    "Symfony\\Component\\Serializer\\NameConverter\\MetadataAwareNameConverter";
const CHAIN_LOADER: &str = "serializer.mapping.chain_loader";
const CACHE_WARMER: &str = "serializer.mapping.cache_warmer";
const CLASS_METADATA_FACTORY: &str = "serializer.mapping.class_metadata_factory";
const CONVERTER_ALIAS: &str = "api_platform.name_converter";
const AWARE_CONVERTER: &str = "api_platform.name_converter.metadata_aware";
const RESOURCE_LOADER: &str = "api_platform.validator.mapping.loader.resource_aware";

/// The passes, each with its class and its priority.
const PASSES: [(&str, Process, i64); 10] = [
    (
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\Compiler\\AttributeResourcePass",
        add_resource_classes,
        0,
    ),
    (
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\Compiler\\FilterPass",
        locate_filters,
        0,
    ),
    (
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\Compiler\\MetadataAwareNameConverterPass",
        set_name_converter,
        100,
    ),
    (
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\Compiler\\AuthenticatorManagerPass",
        set_access_checker,
        0,
    ),
    (
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\Compiler\\SerializerMappingLoaderPass",
        add_property_loader,
        0,
    ),
    (
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\Compiler\\ResourceAwareValidatorLoaderPass",
        add_validator_loader,
        0,
    ),
    (
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\Compiler\\ErrorResourceAttributeLoaderPass",
        add_error_loader,
        0,
    ),
    (
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\Compiler\\MutatorPass",
        add_mutators,
        0,
    ),
    (
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\Compiler\\PropertyInfoTagPass",
        copy_property_tags,
        -100,
    ),
    (
        "ApiPlatform\\Symfony\\Bundle\\DependencyInjection\\Compiler\\ItemNormalizerDecorationBcPass",
        route_denormalization,
        10,
    ),
];

/// `build()` of the bundle.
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

/// The resources that are classes of services.
fn add_resource_classes(container: &mut ContainerBuilder) -> Result<()> {
    const PARAMETER: &str = "api_platform.class_name_resources";
    let known = container.get_parameter(PARAMETER)?;
    let known = known.as_array().cloned().unwrap_or_default();
    let classes = container
        .get_definitions()
        .iter()
        .filter(|(_, definition)| definition.has_tag("api_platform.resource"))
        .map(|(_, definition)| definition.class().map_or(Value::Null, Value::from));
    let classes = PhpArray::list(known.values().cloned().chain(classes));
    container.set_parameter(PARAMETER, config::unique_values(&classes))
}

/// The filters by the id of their tag, else of their service.
fn locate_filters(container: &mut ContainerBuilder) -> Result<()> {
    let mut filters = PhpArray::new();
    for (service, attributes) in tagged(container, "api_platform.filter")? {
        let id = config::opt_string(&attributes, "id").unwrap_or_else(|| service.clone());
        filters.insert(id.as_str(), reference(service));
    }
    container
        .get_definition("api_platform.filter_locator")?
        .add_argument(filters);
    Ok(())
}

fn set_name_converter(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has_definition(CLASS_METADATA_FACTORY) {
        return Ok(());
    }
    let fallback = if container.has_alias(CONVERTER_ALIAS) {
        reference(container.get_alias(CONVERTER_ALIAS)?.to_string())
    } else {
        Value::Null
    };
    container
        .register(AWARE_CONVERTER, Some(NAME_CONVERTER))?
        .set_arguments(php_array![reference(CLASS_METADATA_FACTORY), fallback]);
    container.set_alias(CONVERTER_ALIAS, AWARE_CONVERTER)?;
    Ok(())
}

fn set_access_checker(container: &mut ContainerBuilder) -> Result<()> {
    if container.has("security.authenticator.manager") {
        container
            .get_definition("api_platform.security.resource_access_checker")?
            .set_argument(5, false);
    }
    Ok(())
}

/// The list `loaders` with one more.
fn with_loader(loaders: &Value, loader: Value) -> PhpArray {
    let loaders = loaders.as_array().into_iter().flat_map(PhpArray::values);
    PhpArray::list(loaders.cloned().chain([loader]))
}

fn add_property_loader(container: &mut ContainerBuilder) -> Result<()> {
    let loader = container.get_definition("api_platform.serializer.property_metadata_loader")?;
    let loaders = container.get_definition(CHAIN_LOADER)?.argument(0)?;
    container
        .get_definition(CACHE_WARMER)?
        .replace_argument(0, with_loader(&loaders, loader.to_value()))?;
    Ok(())
}

fn add_validator_loader(container: &mut ContainerBuilder) -> Result<()> {
    if container.has_definition("validator.builder") && container.has_definition(RESOURCE_LOADER) {
        container
            .get_definition("validator.builder")?
            .add_method_call("addLoader", php_array![reference(RESOURCE_LOADER)], false)?;
    }
    Ok(())
}

/// The attributes of the two resources for errors are read, also when the
/// application reads no attributes.
fn add_error_loader(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has_definition(CHAIN_LOADER) {
        return Ok(());
    }
    let chain = container.get_definition(CHAIN_LOADER)?;
    let loaders = chain.argument(0)?;
    let classes = container.class_registry();
    let mut definitions = loaders.as_array().into_iter().flat_map(PhpArray::values);
    let reads_attributes = definitions.any(|loader| {
        Definition::from_value(loader)
            .and_then(|loader| loader.class())
            .is_some_and(|class| {
                class == ATTRIBUTE_LOADER || classes.is_a(&class, ATTRIBUTE_LOADER)
            })
    });
    if reads_attributes {
        return Ok(());
    }
    let mapped = php_array![
        ERROR => php_array![ERROR],
        VALIDATION_EXCEPTION => php_array![VALIDATION_EXCEPTION],
    ];
    let loader = Definition::new(Some(ATTRIBUTE_LOADER), php_array![true, mapped]);
    chain.replace_argument(0, with_loader(&loaders, loader.to_value()))?;
    if container.has_definition(CACHE_WARMER) {
        let warmer = container.get_definition(CACHE_WARMER)?;
        let loaders = warmer.argument(0)?;
        warmer.replace_argument(0, with_loader(&loaders, loader.to_value()))?;
    }
    Ok(())
}

fn add_mutators(container: &mut ContainerBuilder) -> Result<()> {
    for (kind, name) in [
        ("resource", "resourceClass"),
        ("operation", "operationName"),
    ] {
        let collection = format!("api_platform.metadata.mutator_collection.{kind}");
        if !container.has_definition(&collection) {
            continue;
        }
        let collection = container.get_definition(&collection)?;
        for (id, attributes) in tagged(container, &format!("api_platform.{kind}_mutator"))? {
            let target = config::get(&attributes, name).clone();
            collection.add_method_call("add", php_array![target, reference(id)], false)?;
        }
    }
    Ok(())
}

/// The extractors of `PropertyInfo` are also those of the API.
fn copy_property_tags(container: &mut ContainerBuilder) -> Result<()> {
    for suffix in ["list", "type", "description", "access", "initializable"] {
        let public = format!("property_info.{suffix}_extractor");
        let private = format!("api_platform.{public}");
        for (id, tags) in container.find_tagged_service_ids(&public, false)?.iter() {
            let definition = container.get_definition(id)?;
            if definition.has_tag(&private) {
                continue;
            }
            for attributes in tags.values() {
                let attributes = attributes.as_array().cloned().unwrap_or_default();
                definition.add_tag(&private, attributes);
            }
        }
    }
    Ok(())
}

/// A decorator of a normalizer that also denormalizes still gets both
/// calls.
fn route_denormalization(container: &mut ContainerBuilder) -> Result<()> {
    for format in ["serializer", "jsonld", "jsonapi", "graphql"] {
        let normalizer = format!("api_platform.{format}.normalizer.item");
        let denormalizer = format!("api_platform.{format}.denormalizer.item");
        if !container.has_definition(&normalizer) || !container.has_definition(&denormalizer) {
            continue;
        }
        let decorators = decorators(container, &normalizer, true)?;
        if decorators.is_empty() || !self::decorators(container, &denormalizer, false)?.is_empty() {
            continue;
        }
        container
            .get_definition(&denormalizer)?
            .clear_tag("serializer.normalizer");
        for id in decorators {
            let message = format!(
                "Service \"{id}\" decorates \"{normalizer}\" and implements \"{DENORMALIZER}\": denormalization is routed through the decorated normalizer for backward compatibility. Decorate \"{denormalizer}\" instead."
            );
            trigger_deprecation(b"api-platform/core", b"4.4", message.as_bytes());
        }
    }
    Ok(())
}

/// The services of the application that decorate `decorated`.
fn decorators(
    container: &ContainerBuilder,
    decorated: &str,
    only_denormalizers: bool,
) -> Result<Vec<String>> {
    let classes = container.class_registry();
    let mut ids = Vec::new();
    for (id, definition) in container.get_definitions().iter() {
        let is_decorator = definition
            .decorated_service()
            .is_some_and(|service| service.id == decorated);
        if id.starts_with("api_platform.") || !is_decorator {
            continue;
        }
        if only_denormalizers {
            let class = definition.class().map_or(Value::Null, Value::from);
            let class = container.get_parameter_bag().resolve_value(&class, &[])?;
            if !classes.is_a(&config::string(&class), DENORMALIZER) {
                continue;
            }
        }
        ids.push(id.to_owned());
    }
    Ok(ids)
}
