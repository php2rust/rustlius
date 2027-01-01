//! `Sylius\Resource\Metadata\Registry`: the metadata of all resources.
//!
//! Upstream: sylius/resource-bundle src/Component/src/Metadata/Registry.php

use std::sync::{Arc, PoisonError, RwLock};

use package_bundle::service::{Service, add_class, argument, text, typed_argument};
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::exception::Error;

use crate::metadata::Metadata;
use crate::metadata_object::metadata_value;

const CLASS: &str = "Sylius\\Resource\\Metadata\\Registry";
const INTERFACE: &str = "Sylius\\Resource\\Metadata\\RegistryInterface";

/// The metadata of all resources, in the order of their registration.
#[derive(Debug, Default)]
pub struct Registry {
    metadata: RwLock<Vec<Arc<Metadata>>>,
}

impl Registry {
    /// `getAll()`.
    pub fn all(&self) -> Vec<Arc<Metadata>> {
        self.metadata
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// `get($alias)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` when there is no such resource.
    pub fn get(&self, alias: &str) -> Result<Arc<Metadata>, Thrown> {
        self.find(|metadata| metadata.alias() == alias)
            .ok_or_else(|| invalid_argument(format!("Resource \"{alias}\" does not exist.")))
    }

    /// `getByClass($className)`, `None` when no resource has the model
    /// `class`.
    pub fn by_class(&self, class: &str) -> Option<Arc<Metadata>> {
        self.find(|metadata| metadata.class("model").as_deref() == Some(class))
    }

    /// `add($metadata)`.
    pub fn add(&self, metadata: Metadata) {
        let mut all = self
            .metadata
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let metadata = Arc::new(metadata);
        match all.iter_mut().find(|old| old.alias() == metadata.alias()) {
            Some(old) => *old = metadata,
            None => all.push(metadata),
        }
    }

    /// The registry of a service.
    pub fn of(value: &Value) -> Option<Arc<Self>> {
        Service::<Arc<Self>>::of(value).cloned()
    }

    /// The registry that the constructor of `class` takes at `position`.
    ///
    /// # Errors
    ///
    /// PHP's `TypeError` for another argument.
    pub fn argument(
        arguments: &PhpArray,
        class: &str,
        position: (i64, &str),
    ) -> Result<Arc<Self>, Error> {
        typed_argument(arguments, class, position, INTERFACE, Self::of)
    }

    fn find(&self, matches: impl Fn(&Metadata) -> bool) -> Option<Arc<Metadata>> {
        self.metadata
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .find(|metadata| matches(metadata))
            .cloned()
    }

    /// `$registry->$name(...$arguments)`.
    fn call(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let first = || arguments.first().map_or_default(text);
        match name.to_ascii_lowercase().as_str() {
            "addfromaliasandconfiguration" => {
                Some(self.add_from_alias_and_configuration(arguments))
            }
            "get" => Some(self.get(&first()).map(metadata_value)),
            "getall" => {
                let all = self.all().into_iter();
                let pairs = all.map(|metadata| (metadata.alias(), metadata_value(metadata)));
                Some(Ok(pairs.collect::<PhpArray>().into()))
            }
            "getbyclass" => {
                let class = first();
                let metadata = self.by_class(&class).ok_or_else(|| {
                    invalid_argument(format!(
                        "Resource with model class \"{class}\" does not exist."
                    ))
                });
                Some(metadata.map(metadata_value))
            }
            _ => None,
        }
    }

    /// `addFromAliasAndConfiguration($alias, $configuration)`.
    fn add_from_alias_and_configuration(&self, arguments: &[Value]) -> Result<Value, Thrown> {
        let arguments = PhpArray::list(arguments.iter().cloned());
        let alias = text(&argument(&arguments, 0, "alias"));
        let Value::Array(configuration) = argument(&arguments, 1, "configuration") else {
            return Err(invalid_argument(
                "The configuration is not an array.".to_owned(),
            ));
        };
        self.add(
            Metadata::from_alias_and_configuration(&alias, configuration)
                .map_err(|error| Thrown::new(error.class(), error.message(), error.code()))?,
        );
        Ok(Value::Null)
    }
}

fn invalid_argument(message: String) -> Thrown {
    Thrown::new("InvalidArgumentException", message, 0)
}

/// Gives the class of the registry its constructor.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    add_class(classes, CLASS, &[INTERFACE], |_| {
        Ok(Service::new(CLASS, Arc::new(Registry::default()))
            .implementing(&[INTERFACE])
            .with_methods(
                &[
                    "addFromAliasAndConfiguration",
                    "get",
                    "getAll",
                    "getByClass",
                ],
                |registry, name, arguments| registry.call(name, arguments),
            )
            .into_value())
    });
}
