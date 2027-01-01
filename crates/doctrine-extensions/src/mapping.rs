//! What the mapping files of the entities say about the extensions: the
//! elements in the namespace of the extensions.
//!
//! Port of `Mapping/ExtensionMetadataFactory.php`, `Mapping/Driver/Chain.php`
//! and the part of `Mapping/MappedEventSubscriber.php` that keeps what was
//! read. Only XML files are read: an entity with attributes has no extensions.
//!
//! Upstream: gedmo/doctrine-extensions src/Mapping/ExtensionMetadataFactory.php

use std::any::type_name;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, PoisonError, RwLock};

use doctrine_bundle::services::orm::BundleMappingDriver;
use php_class::Outcome;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::mapping::driver::{XmlDriver, XmlElement};
use php2rs_doctrine_orm::mapping::{ClassMetadata, ClassMetadataInfo};
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory as _;
use php2rs_doctrine_persistence::mapping::driver::{FileDriver, MappingDriver, MappingDriverChain};
use php2rs_doctrine_persistence::php_reflection::class_parents;

/// The namespace of the elements of the extensions.
const NAMESPACE: &str = "http://gediminasm.org/schemas/orm/doctrine-extensions-mapping";

/// The types of a field for a number.
const INTEGERS: [&str; 4] = ["integer", "smallint", "bigint", "int"];

/// What one extension reads for a class.
pub(crate) trait Mapping: Clone + Default + PartialEq + Send + Sync + 'static {
    /// `readExtendedMetadata()`: adds what the element of a class says.
    fn read(&mut self, element: &XmlElement, class: &ClassMetadataInfo) -> Outcome<()>;
}

/// The mapping of an entity that has the extension.
#[derive(Debug)]
pub(crate) struct Configuration<M> {
    pub mapping: M,
    /// `useObjectClass`: the class that a query names.
    pub class: String,
}

/// What an extension read for each class. As in PHP, all entity managers of
/// the process share it.
pub(crate) struct Configurations<M>(RwLock<Option<HashMap<String, Entry<M>>>>);

type Entry<M> = Option<Arc<Configuration<M>>>;

impl<M: Mapping> Configurations<M> {
    pub const fn new() -> Self {
        Self(RwLock::new(None))
    }

    /// `getConfiguration()`: `None` when the entity does not have the
    /// extension.
    pub fn get(
        &self,
        manager: &Arc<dyn EntityManagerInterface>,
        class: &ClassMetadata,
    ) -> Outcome<Entry<M>> {
        let name = class.read().get_name().to_owned();
        {
            let known = self.0.read().unwrap_or_else(PoisonError::into_inner);
            if let Some(entry) = known.as_ref().and_then(|known| known.get(&name)) {
                return Ok(entry.clone());
            }
        }
        // Another listener can make an entity of the class later, so this
        // answer is not kept.
        if class.read().is_mapped_superclass {
            return Ok(None);
        }
        let entry = read::<M>(manager, class)?.map(Arc::new);
        self.0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert_default()
            .insert(name, entry.clone());
        Ok(entry)
    }
}

impl<M> fmt::Debug for Configurations<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(type_name::<Self>()).finish_non_exhaustive()
    }
}

/// `getExtensionMetadata()`: the mapping of the parent classes, then that of
/// the class.
fn read<M: Mapping>(
    manager: &Arc<dyn EntityManagerInterface>,
    class: &ClassMetadata,
) -> Outcome<Option<Configuration<M>>> {
    let class = class.read();
    let Some(driver) = manager.get_configuration().get_metadata_driver_impl() else {
        return Ok(None);
    };
    let mut mapping = M::default();
    let mut name = class.get_name().to_owned();
    let factory = manager.get_metadata_factory();
    for parent in class_parents(&name).unwrap_or_default().iter().rev() {
        if !factory.has_metadata_for(parent) && manager.is_transient(parent)? {
            continue;
        }
        let parent = manager.get_class_metadata(parent)?;
        let parent = parent.read();
        read_class(&mut mapping, &*driver, &parent)?;
        let is_base = !parent.is_inheritance_type_none() && parent.parent_classes.is_empty();
        if is_base && mapping != M::default() {
            parent.get_name().clone_into(&mut name);
        }
    }
    read_class(&mut mapping, &*driver, &class)?;
    Ok((mapping != M::default()).then_some(Configuration {
        mapping,
        class: name,
    }))
}

fn read_class<M: Mapping>(
    mapping: &mut M,
    driver: &dyn MappingDriver,
    class: &ClassMetadataInfo,
) -> Outcome<()> {
    match element_of(driver, class.get_name())? {
        Some(element) => mapping.read(&element, class),
        None => Ok(()),
    }
}

/// `_getMapping()`, and the choice of `Chain`.
fn element_of(driver: &dyn MappingDriver, class: &str) -> Outcome<Option<XmlElement>> {
    if let Some(driver) = driver.downcast_ref::<BundleMappingDriver>() {
        return element_of(&**driver.get_driver(), class);
    }
    if let Some(chain) = driver.downcast_ref::<MappingDriverChain>() {
        let drivers = chain.get_drivers().into_iter();
        let mut drivers = drivers.filter(|(namespace, _)| class.starts_with(namespace.as_str()));
        let driver = drivers.next().map(|(_, driver)| driver);
        return match driver.or_else(|| chain.get_default_driver()) {
            Some(driver) => element_of(&*driver, class),
            None => Ok(None),
        };
    }
    driver
        .downcast_ref::<FileDriver<XmlDriver>>()
        .map(|driver| driver.get_element(class))
        .transpose()
}

/// `isset($element->children(GEDMO_NAMESPACE_URI)->$name)`: the element of an
/// extension.
pub(crate) fn extension(element: &XmlElement, name: &str) -> Option<XmlElement> {
    let mut elements = element.children_in(NAMESPACE).into_iter();
    elements.find(|element| element.get_name() == name)
}

/// The name of each field that has the element `name`, and the element.
pub(crate) fn fields(element: &XmlElement, name: &str) -> Vec<(String, XmlElement)> {
    marked(element, "field", "name", name)
}

/// The same for the elements `tag`, which give their name in `attribute`.
pub(crate) fn marked(
    element: &XmlElement,
    tag: &str,
    attribute: &str,
    name: &str,
) -> Vec<(String, XmlElement)> {
    element
        .children_named(tag)
        .iter()
        .filter_map(|field| {
            let found = extension(field, name)?;
            Some((field.attr(attribute).unwrap_or_default().to_owned(), found))
        })
        .collect()
}

/// `isValidField()`: whether the field is a number.
pub(crate) fn is_integer(class: &ClassMetadataInfo, field: &str) -> Outcome<bool> {
    Ok(INTEGERS.contains(&class.get_field_mapping(field)?.r#type.as_str()))
}

/// `InvalidMappingException`.
pub(crate) fn invalid(message: String) -> Thrown {
    Thrown::new("Gedmo\\Exception\\InvalidMappingException", message, 0)
}
