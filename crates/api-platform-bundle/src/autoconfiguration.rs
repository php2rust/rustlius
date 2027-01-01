//! The tags that the classes of an application get.
//!
//! Upstream: api-platform/symfony Bundle/DependencyInjection/ApiPlatformExtension.php

use std::sync::Arc;

use package_bundle::autoconfiguration::{class_name, given};
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use symfony_dependency_injection::class_metadata::{AttributeMetadata, Reflector};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Error;

/// The interfaces that give a tag.
const INTERFACES: [(&str, &str); 6] = [
    (
        "ApiPlatform\\Metadata\\FilterInterface",
        "api_platform.filter",
    ),
    (
        "ApiPlatform\\State\\ProviderInterface",
        "api_platform.state_provider",
    ),
    (
        "ApiPlatform\\State\\ProcessorInterface",
        "api_platform.state_processor",
    ),
    (
        "ApiPlatform\\Metadata\\UriVariableTransformerInterface",
        "api_platform.uri_variables.transformer",
    ),
    (
        "ApiPlatform\\State\\ParameterProviderInterface",
        "api_platform.parameter_provider",
    ),
    (
        "ApiPlatform\\HttpCache\\PurgeTagProviderInterface",
        "api_platform.http_cache.purge_tag_provider",
    ),
];

/// The attributes, below `ApiPlatform\Metadata`, of a class that is a
/// resource.
const RESOURCES: [&str; 18] = [
    "McpTool",
    "McpResource",
    "Patch",
    "Delete",
    "GraphQl\\DeleteMutation",
    "GraphQl\\Subscription",
    "GraphQl\\Query",
    "Get",
    "QueryParameter",
    "GraphQl\\Mutation",
    "GraphQl\\QueryCollection",
    "NotExposed",
    "HeaderParameter",
    "ScalarHeaderParameter",
    "Post",
    "GetCollection",
    "Put",
    "ApiResource",
];

/// An attribute of a service that changes resources or operations.
#[derive(Clone, Copy, Debug)]
struct Mutator {
    attribute: &'static str,
    interface: &'static str,
    tag: &'static str,
    /// The parameter of the attribute and the name in the tag.
    parameter: &'static str,
    title: &'static str,
}

const MUTATORS: [Mutator; 2] = [
    Mutator {
        attribute: "ApiPlatform\\Metadata\\AsResourceMutator",
        interface: "ApiPlatform\\Metadata\\ResourceMutatorInterface",
        tag: "api_platform.resource_mutator",
        parameter: "resourceClass",
        title: "Resource mutator",
    },
    Mutator {
        attribute: "ApiPlatform\\Metadata\\AsOperationMutator",
        interface: "ApiPlatform\\Metadata\\OperationMutatorInterface",
        tag: "api_platform.operation_mutator",
        parameter: "operationName",
        title: "Operation mutator",
    },
];

/// Gives the tag of each pair to the classes with the interface.
pub fn tag_interfaces(container: &mut ContainerBuilder, interfaces: &[(&str, &str)]) {
    for (interface, tag) in interfaces {
        container
            .register_for_autoconfiguration(interface)
            .add_tag(tag, PhpArray::new());
    }
}

/// The tags that do not depend on the configuration.
pub fn register(container: &mut ContainerBuilder) {
    tag_interfaces(container, &INTERFACES);
    for mutator in MUTATORS {
        register_mutator(container, mutator);
    }
    for name in RESOURCES {
        container.register_attribute_for_autoconfiguration(
            &format!("ApiPlatform\\Metadata\\{name}"),
            Arc::new(
                |definition: &Definition, _: &AttributeMetadata, _: &Reflector| {
                    definition
                        .set_abstract(true)
                        .add_tag("api_platform.resource", PhpArray::new());
                    Ok(())
                },
            ),
        );
    }
}

fn register_mutator(container: &mut ContainerBuilder, mutator: Mutator) {
    let classes = container.class_registry();
    container.register_attribute_for_autoconfiguration(
        mutator.attribute,
        Arc::new(
            move |definition: &Definition, attribute: &AttributeMetadata, reflector: &Reflector| {
                if let Some(class) = class_name(reflector)
                    && !classes.is_a(class, mutator.interface)
                {
                    return Err(Error::runtime(format!(
                        "{} \"{class}\" should implement {}",
                        mutator.title, mutator.interface
                    )));
                }
                let value = given(attribute, 0, mutator.parameter);
                definition.add_tag(mutator.tag, php_array![mutator.parameter => value]);
                Ok(())
            },
        ),
    );
}
