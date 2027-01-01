//! Passes that give the services with a tag to a registry.
//!
//! Upstream: none (the same pass is in several bundles of Sylius)

use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::{Error, Result};
use symfony_dependency_injection::reference::Reference;

/// `new Reference($id)`.
pub fn reference(id: impl Into<String>) -> Value {
    Value::from(Reference::new(id))
}

/// Each tag `tag` of each service, with the id of the service.
pub fn tagged(container: &mut ContainerBuilder, tag: &str) -> Result<Vec<(String, PhpArray)>> {
    let services = container.find_tagged_service_ids(tag, false)?;
    Ok(services
        .iter()
        .flat_map(|(id, tags)| {
            tags.values()
                .map(|attributes| {
                    (
                        id.to_owned(),
                        attributes.as_array().cloned().unwrap_or_default(),
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect())
}

/// The services with `tag` as a list of references.
pub fn tagged_references(container: &mut ContainerBuilder, tag: &str) -> Result<PhpArray> {
    let services = container.find_tagged_service_ids(tag, false)?;
    Ok(PhpArray::list(services.iter().map(|(id, _)| reference(id))))
}

/// An error with `message` when one of `names` is not set.
pub fn require(attributes: &PhpArray, names: &[&str], message: impl Into<String>) -> Result<()> {
    if names.iter().all(|name| config::isset(attributes, name)) {
        Ok(())
    } else {
        Err(Error::invalid_argument(message))
    }
}

/// A registry of services by a type, with a registry of their forms.
#[derive(Clone, Copy, Debug)]
pub struct TypeRegistry {
    /// The registry of the services.
    pub registry: &'static str,
    /// The registry of their forms.
    pub forms: &'static str,
    /// The tag of the services.
    pub tag: &'static str,
    /// The attribute of the tag with the type.
    pub key: &'static str,
    /// The attributes that a tag must have.
    pub required: &'static [&'static str],
    /// The error when one is missing; `{id}` is the service.
    pub message: &'static str,
    /// The parameter with the label of each type.
    pub parameter: &'static str,
}

impl TypeRegistry {
    /// Registers each service and its form.
    pub fn fill(&self, container: &mut ContainerBuilder) -> Result<()> {
        if !container.has(self.registry) || !container.has(self.forms) {
            return Ok(());
        }
        let registry = container.get_definition(self.registry)?;
        let forms = container.get_definition(self.forms)?;
        let mut labels = PhpArray::new();
        for (id, attributes) in tagged(container, self.tag)? {
            require(
                &attributes,
                self.required,
                self.message.replace("{id}", &id),
            )?;
            let type_ = config::get(&attributes, self.key).clone();
            labels.insert(
                config::string(&type_).as_str(),
                config::get(&attributes, "label").clone(),
            );
            registry.add_method_call(
                "register",
                php_array![type_.clone(), reference(id)],
                false,
            )?;
            if config::isset(&attributes, "form_type") {
                let form = config::get(&attributes, "form_type").clone();
                forms.add_method_call("add", php_array![type_, "default", form], false)?;
            }
        }
        container.set_parameter(self.parameter, labels)
    }
}

/// A registry of resolvers, which are asked by priority.
#[derive(Clone, Copy, Debug)]
pub struct ResolverRegistry {
    /// The registry.
    pub registry: &'static str,
    /// The tag of the resolvers.
    pub tag: &'static str,
    /// The error when `type` or `label` is missing.
    pub message: &'static str,
    /// The parameter with the label of each type.
    pub parameter: &'static str,
}

impl ResolverRegistry {
    /// Registers each resolver with its priority.
    pub fn fill(&self, container: &mut ContainerBuilder) -> Result<()> {
        if !container.has_definition(self.registry) {
            return Ok(());
        }
        let registry = container.find_definition(self.registry)?;
        let mut labels = PhpArray::new();
        for (id, attributes) in tagged(container, self.tag)? {
            require(&attributes, &["type", "label"], self.message)?;
            let priority = to_int(config::get(&attributes, "priority"));
            labels.insert(
                config::string(config::get(&attributes, "type")).as_str(),
                config::get(&attributes, "label").clone(),
            );
            registry.add_method_call("register", php_array![reference(id), priority], false)?;
        }
        container.set_parameter(self.parameter, labels)
    }
}

/// What the static method `$class::$method()` returns, when `class` is an
/// `interface`.
pub fn static_value(
    container: &ContainerBuilder,
    class: &str,
    interface: &str,
    method: &str,
) -> Option<Value> {
    let classes = container.class_registry();
    if !classes.is_a(class, interface) {
        return None;
    }
    let class = classes.class(class)?;
    let (_, method) = classes.find_method(&class, method)?;
    method.returns.filter(|value| !value.is_null())
}
