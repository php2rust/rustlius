//! Port of sylius/attribute-bundle: attributes of products and other subjects.
//!
//! Upstream: sylius/attribute-bundle

mod configuration;
mod constants;
pub mod doctrine;
pub mod form;
mod resources;
pub mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::pass::add_passes;
use package_bundle::registry::{reference, require};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

const ALIAS: &str = "sylius_attribute";
/// The registry of the attribute types.
const TYPES: &str = "sylius.registry.attribute_type";
/// The registry of their forms.
const FORMS: &str = "sylius.form_registry.attribute_type";

/// The bundle of sylius/attribute-bundle.
#[derive(Debug)]
pub struct SyliusAttributeBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusAttributeBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\AttributeBundle\\SyliusAttributeBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\AttributeBundle\\DependencyInjection\\SyliusAttributeExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/AttributeBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        form::declare();
        validator::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Attribute\\Model")?;
        add_passes(
            container,
            &[
                (
                    "Sylius\\Bundle\\AttributeBundle\\DependencyInjection\\Compiler\\RegisterAttributeTypePass",
                    register_types,
                ),
                (
                    "Sylius\\Bundle\\AttributeBundle\\DependencyInjection\\Compiler\\RegisterAttributeFactoryPass",
                    register_factories,
                ),
            ],
        )?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        let subjects = config::array(config, "resources");
        services
            .container()
            .set_parameter("sylius.attribute.subjects", subjects.clone())?;
        register_resources(
            ALIAS,
            "sylius",
            config,
            &resolve_resources(&subjects),
            &mut services.container(),
        )?;
        autoconfigure(&mut services.container());
        Ok(())
    }
}

/// The tag of each attribute of a service.
fn autoconfigure(container: &mut ContainerBuilder) {
    tag_attribute(
        container,
        "Sylius\\Bundle\\AttributeBundle\\Attribute\\AsAttributeType",
        "sylius.attribute.type",
        vec![
            TagValue::new("attribute_type", 0, Value::Null).of("type"),
            TagValue::new("label", 1, Value::Null),
            TagValue::new("form_type", 2, Value::Null).of("formType"),
            TagValue::new("priority", 3, 0),
            TagValue::new("configuration_form_type", 4, Value::Null).of("configurationFormType"),
        ],
    );
}

/// A resource for each subject and each of its parts, such as
/// `product_attribute`; the parameter `sylius.attribute.subjects` has the subjects.
fn resolve_resources(subjects: &PhpArray) -> PhpArray {
    let mut resolved = PhpArray::new();
    for (subject, parts) in subjects {
        for (part, resource) in parts.as_array().into_iter().flatten() {
            if resource.as_array().is_some() {
                let name = format!("{}_{}", config::key(subject), config::key(part));
                resolved.insert(name.as_str(), resource.clone());
            }
        }
    }
    resolved
}

/// The types of an attribute and their forms.
fn register_types(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has_definition(TYPES) || !container.has_definition(FORMS) {
        return Ok(());
    }
    let registry = container.get_definition(TYPES)?;
    let forms = container.get_definition(FORMS)?;
    let mut labels = PhpArray::new();
    for (id, tags) in container
        .find_tagged_service_ids("sylius.attribute.type", false)?
        .iter()
    {
        let attributes = tags
            .values()
            .next()
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        require(
            &attributes,
            &["attribute_type", "label", "form_type"],
            "Tagged attribute type needs to have `attribute_type`, `label` and `form_type` attributes.",
        )?;
        let value = |name| config::get(&attributes, name).clone();
        registry.add_method_call(
            "register",
            php_array![value("attribute_type"), reference(id)],
            false,
        )?;
        for (kind, form) in [
            ("default", "form_type"),
            ("configuration", "configuration_form_type"),
        ] {
            if config::isset(&attributes, form) {
                forms.add_method_call(
                    "add",
                    php_array![value("attribute_type"), kind, value(form)],
                    false,
                )?;
            }
        }
        labels.insert(
            config::string(&value("attribute_type")).as_str(),
            value("label"),
        );
    }
    container.set_parameter("sylius.attribute.attribute_types", labels)
}

/// The factory of each attribute also knows the types.
fn register_factories(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has_definition(TYPES) {
        return Ok(());
    }
    let subjects = container.get_parameter("sylius.attribute.subjects")?;
    for subject in subjects.as_array().into_iter().flat_map(PhpArray::keys) {
        let id = format!("sylius.factory.{}_attribute", config::key(subject));
        let decorated = Value::from(container.get_definition(&id)?);
        let factory = Definition::new(
            Some("Sylius\\Component\\Attribute\\Factory\\AttributeFactory"),
            php_array![decorated, reference(TYPES)],
        );
        factory.set_public(true);
        container.set_definition(&id, factory)?;
    }
    Ok(())
}
