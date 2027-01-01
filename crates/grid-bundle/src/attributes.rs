//! The tags that services get from their interfaces and attributes.
//!
//! Upstream: sylius/grid-bundle
//! src/Bundle/DependencyInjection/SyliusGridExtension.php

use std::sync::Arc;

use package_bundle::autoconfiguration::{class_name, given, tag_attribute};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::class_metadata::{AttributeMetadata, Reflector};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Error;

use crate::compiler::{FIELD_TAG, FILTER_TAG, GRID_TAG, INVOKABLE_TAG, MUTATOR_TAG};

const GRID_INTERFACE: &str = "Sylius\\Bundle\\GridBundle\\Grid\\GridInterface";
const MUTATOR_INTERFACE: &str = "Sylius\\Component\\Grid\\Mutator\\GridMutatorInterface";

/// The tag of each interface.
const INTERFACES: [(&str, &str); 3] = [
    (GRID_INTERFACE, GRID_TAG),
    (
        "Sylius\\Component\\Grid\\Filtering\\ConfigurableFilterInterface",
        FILTER_TAG,
    ),
    (
        "Sylius\\Component\\Grid\\Data\\DataProviderInterface",
        "sylius.grid_data_provider",
    ),
];

/// Registers the interfaces and the attributes.
pub fn register(container: &mut ContainerBuilder) {
    for (interface, tag) in INTERFACES {
        container
            .register_for_autoconfiguration(interface)
            .add_tag(tag, PhpArray::new());
    }
    container.register_attribute_for_autoconfiguration(
        "Sylius\\Component\\Grid\\Attribute\\AsFilter",
        Arc::new(
            |definition: &Definition, attribute: &AttributeMetadata, reflector: &Reflector| {
                definition.add_tag(
                    FILTER_TAG,
                    php_array![
                        "type" => or_class(given(attribute, 1, "type"), reflector),
                        "form_type" => given(attribute, 0, "formType"),
                        "template" => given(attribute, 2, "template"),
                    ],
                );
                Ok(())
            },
        ),
    );
    register_grids(container);
    container.register_attribute_for_autoconfiguration(
        "Sylius\\Component\\Grid\\Attribute\\AsField",
        Arc::new(
            |definition: &Definition, attribute: &AttributeMetadata, reflector: &Reflector| {
                let type_ = or_class(given(attribute, 0, "type"), reflector);
                definition.add_tag(FIELD_TAG, php_array!["type" => type_]);
                Ok(())
            },
        ),
    );
    register_mutators(container);
    tag_attribute(
        container,
        "Sylius\\Component\\Grid\\Annotation\\AsGridFieldCallableService",
        "sylius.grid_field_callable_service",
        Vec::new(),
    );
}

/// The name of the class when `value` is `null`.
fn or_class(value: Value, reflector: &Reflector) -> Value {
    if value.is_null() {
        class_name(reflector).map_or(Value::Null, Value::from)
    } else {
        value
    }
}

/// `InvokableGridPass::autoconfigureFromAttribute()`.
fn register_grids(container: &mut ContainerBuilder) {
    let classes = container.class_registry();
    container.register_attribute_for_autoconfiguration(
        "Sylius\\Component\\Grid\\Attribute\\AsGrid",
        Arc::new(
            move |definition: &Definition, attribute: &AttributeMetadata, reflector: &Reflector| {
                if class_name(reflector).is_some_and(|class| classes.is_a(class, GRID_INTERFACE)) {
                    return Ok(());
                }
                definition.add_tag(
                    INVOKABLE_TAG,
                    php_array![
                        "name" => or_class(given(attribute, 1, "name"), reflector),
                        "resourceClass" => given(attribute, 0, "resourceClass"),
                        "buildMethod" => given(attribute, 2, "buildMethod"),
                        "provider" => given(attribute, 3, "provider"),
                    ],
                );
                Ok(())
            },
        ),
    );
}

fn register_mutators(container: &mut ContainerBuilder) {
    let classes = container.class_registry();
    container.register_attribute_for_autoconfiguration(
        "Sylius\\Component\\Grid\\Attribute\\AsGridMutator",
        Arc::new(
            move |definition: &Definition, attribute: &AttributeMetadata, reflector: &Reflector| {
                if let Some(class) = class_name(reflector)
                    && !classes.is_a(class, MUTATOR_INTERFACE)
                {
                    return Err(Error::runtime(format!(
                        "Grid mutator \"{class}\" should implement {MUTATOR_INTERFACE}"
                    )));
                }
                definition.add_tag(
                    MUTATOR_TAG,
                    php_array![
                        "grid" => given(attribute, 0, "grid"),
                        "priority" => given(attribute, 1, "priority"),
                    ],
                );
                Ok(())
            },
        ),
    );
}
