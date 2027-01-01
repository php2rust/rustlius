//! `registerAttributeForAutoconfiguration()` with a function that adds
//! one tag, whose values are the arguments of the attribute.
//!
//! Upstream: none

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::bundle_support::attribute_argument;
use symfony_dependency_injection::class_metadata::{AttributeMetadata, Reflector};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;

/// One value of the tag: a parameter of the attribute's constructor.
#[derive(Clone, Debug)]
pub struct TagValue {
    /// The name in the tag.
    pub name: &'static str,
    /// The name of the parameter.
    pub parameter: &'static str,
    /// The position of the parameter.
    pub position: i64,
    /// Its default.
    pub default: Value,
}

impl TagValue {
    /// The parameter at `position`, with the same `name` in the tag.
    pub fn new(name: &'static str, position: i64, default: impl Into<Value>) -> Self {
        Self {
            name,
            parameter: name,
            position,
            default: default.into(),
        }
    }

    /// The parameter has another name than the value of the tag.
    #[must_use]
    pub const fn of(mut self, parameter: &'static str) -> Self {
        self.parameter = parameter;
        self
    }
}

/// A service with the attribute `class` gets the tag `tag`.
pub fn tag_attribute(
    container: &mut ContainerBuilder,
    class: &str,
    tag: &'static str,
    values: Vec<TagValue>,
) {
    container.register_attribute_for_autoconfiguration(
        class,
        Arc::new(
            move |definition: &Definition, attribute: &AttributeMetadata, _: &Reflector| {
                let mut attributes = PhpArray::new();
                for value in &values {
                    let given =
                        attribute_argument(&attribute.arguments, value.position, value.parameter);
                    attributes.insert(value.name, given.unwrap_or(&value.default).clone());
                }
                definition.add_tag(tag, attributes);
                Ok(())
            },
        ),
    );
}
