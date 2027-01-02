//! The mapping of a field or of an association as an object that code can
//! change, such as a listener of `loadClassMetadata`.
//!
//! The metadata keeps its mappings as Rust values. Thus an object of this
//! module knows the metadata that it comes from, and writes each change back.
//!
//! Upstream: doctrine/orm src/Mapping/FieldMapping.php src/Mapping/AssociationMapping.php
//! Upstream: doctrine/orm src/Mapping/ArrayAccessImplementation.php

use std::sync::{Arc, PoisonError, RwLock};

use php_class::{Outcome, Php as _};
use php2rs_compatibility_tools::value::object::GenericObject;
use php2rs_compatibility_tools::value::{
    Key, Object, PhpArray, PhpObject, PhpString, Thrown, Value,
};
use php2rs_doctrine_orm::mapping::{AssociationMapping, ClassMetadata};

const NAMESPACE: &str = "Doctrine\\ORM\\Mapping\\";

/// A mapping of the metadata of a class.
#[derive(Debug)]
struct Root {
    class: Arc<ClassMetadata>,
    /// `fieldMappings`, `associationMappings` or `embeddedClasses`.
    property: String,
    key: Key,
    mapping: RwLock<Value>,
}

/// A mapping, or an object in it, such as a join column.
#[derive(Debug)]
struct MappingObject {
    root: Arc<Root>,
    /// The properties and elements from the mapping to this object.
    path: Vec<Key>,
    class: String,
}

/// The mappings in a property of the metadata, as objects that change it.
pub(crate) fn objects_of(class: &Arc<ClassMetadata>, property: &str, mappings: &PhpArray) -> Value {
    let mut objects = PhpArray::new();
    for (key, mapping) in mappings.iter() {
        let root = Root {
            class: Arc::clone(class),
            property: property.to_owned(),
            key: key.clone(),
            mapping: RwLock::new(mapping.clone()),
        };
        objects.insert(key.clone(), wrapped(&Arc::new(root), Vec::new(), mapping));
    }
    objects.into()
}

/// The value with objects of this module for the objects of the ORM in it.
fn wrapped(root: &Arc<Root>, path: Vec<Key>, value: &Value) -> Value {
    match value {
        Value::Object(object) if object.class().starts_with(NAMESPACE) => {
            Value::new_object(MappingObject {
                root: Arc::clone(root),
                class: object.class().to_owned(),
                path,
            })
        }
        Value::Array(array) => {
            let mut elements = PhpArray::new();
            for (key, element) in array.iter() {
                let path = path.iter().chain([key]).cloned().collect();
                elements.insert(key.clone(), wrapped(root, path, element));
            }
            elements.into()
        }
        value => value.clone(),
    }
}

/// The value at `path`.
fn at(value: &Value, path: &[Key]) -> Option<Value> {
    let Some((key, rest)) = path.split_first() else {
        return Some(value.clone());
    };
    let inner = match value {
        Value::Object(object) => object.properties().get(key).cloned(),
        Value::Array(array) => array.get(key).cloned(),
        _ => None,
    };
    at(&inner?, rest)
}

/// The value with `new` at `path`.
fn replaced(value: &Value, path: &[Key], new: Value) -> Value {
    let Some((key, rest)) = path.split_first() else {
        return new;
    };
    let inner = |members: &PhpArray| {
        let mut members = members.clone();
        let old = members.get(key).cloned().unwrap_or_default();
        members.insert(key.clone(), replaced(&old, rest, new));
        members
    };
    match value {
        Value::Object(object) => Value::new_object(GenericObject::new(
            object.class(),
            inner(&object.properties()),
        )),
        Value::Array(array) => inner(array).into(),
        _ => inner(&PhpArray::new()).into(),
    }
}

impl Root {
    fn mapping(&self) -> Value {
        self.mapping
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Changes the mapping here and in the metadata, if it is still there.
    fn change(&self, mapping: Value) -> Outcome<()> {
        let mut class = self.class.write();
        if let Some(old @ Value::Array(_)) = class.property_value(&self.property)
            && old.has_item(&self.key.clone().into())?
        {
            let path = [self.key.clone()];
            let new = replaced(&old, &path, mapping.clone());
            if let Err(error) = class.set_property_value(&self.property, &new) {
                class.set_property_value(&self.property, &old)?;
                return Err(error);
            }
        }
        drop(class);
        *self.mapping.write().unwrap_or_else(PoisonError::into_inner) = mapping;
        Ok(())
    }
}

impl MappingObject {
    fn value(&self) -> Value {
        at(&self.root.mapping(), &self.path).unwrap_or_default()
    }

    /// The association with its methods; `None` for another mapping.
    fn association(&self) -> Option<AssociationMapping> {
        AssociationMapping::from_properties(&self.class, &self.properties(), None)
    }

    fn get(&self, name: &Key) -> Option<Value> {
        let value = self.properties().get(name).cloned()?;
        let path = self.path.iter().chain([name]).cloned().collect();
        Some(wrapped(&self.root, path, &value))
    }

    fn set(&self, name: &Key, value: Value) -> Outcome<()> {
        let path: Vec<Key> = self.path.iter().chain([name]).cloned().collect();
        self.root
            .change(replaced(&self.root.mapping(), &path, value))
    }

    fn call(&self, name: &str) -> Outcome<Option<Value>> {
        if name == "toarray" {
            return Ok(Some(match self.association() {
                Some(association) => association.to_array()?.into(),
                None => self.properties().into(),
            }));
        }
        let Some(association) = self.association() else {
            return Ok(None);
        };
        Ok(Some(
            match name {
                "type" => return Ok(Some(association.r#type()?.into())),
                "isowningside" => association.is_owning_side(),
                "istoone" => association.is_to_one(),
                "istomany" => association.is_to_many(),
                "istooneowningside" => association.is_to_one_owning_side(),
                "ismanytomanyowningside" => association.is_many_to_many_owning_side(),
                "isonetooneowningside" => association.is_one_to_one_owning_side(),
                "isonetoone" => association.is_one_to_one(),
                "isonetomany" => association.is_one_to_many(),
                "ismanytoone" => association.is_many_to_one(),
                "ismanytomany" => association.is_many_to_many(),
                "isordered" => association.is_ordered(),
                "isindexed" => association.is_indexed(),
                "iscascaderemove" => association.is_cascade_remove(),
                "iscascadepersist" => association.is_cascade_persist(),
                "iscascaderefresh" => association.is_cascade_refresh(),
                "iscascadedetach" => association.is_cascade_detach(),
                _ => return Ok(None),
            }
            .into(),
        ))
    }
}

impl PhpObject for MappingObject {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        match self.value() {
            Value::Object(object) => object.properties(),
            _ => PhpArray::new(),
        }
    }

    fn instance_of(&self, class: &str) -> bool {
        if class == "ArrayAccess" {
            return true;
        }
        let (Some(class), Some(association)) = (class.strip_prefix(NAMESPACE), self.association())
        else {
            return false;
        };
        let (is_owning, is_to_one) = (association.is_owning_side(), association.is_to_one());
        match class {
            "AssociationMapping" => true,
            "OwningSideMapping" => is_owning,
            "InverseSideMapping" => !is_owning,
            "ToManyAssociationMapping" => !is_to_one,
            "ToOneOwningSideMapping" => is_to_one && is_owning,
            "ToManyOwningSideMapping" => !is_to_one && is_owning,
            "ToOneInverseSideMapping" => is_to_one && !is_owning,
            "ToManyInverseSideMapping" => !is_to_one && !is_owning,
            _ => false,
        }
    }

    fn property(&self, name: &[u8]) -> Option<Value> {
        self.get(&Key::from(PhpString::from(name)))
    }

    fn set_property(&self, name: &[u8], value: Value) -> Option<Outcome<()>> {
        Some(self.set(&Key::from(PhpString::from(name)), value))
    }

    fn offset_get(&self, offset: &Value) -> Option<Outcome> {
        let name = Key::from_value(offset)?;
        if let Some(value) = self.get(&name) {
            return Some(Ok(value));
        }
        let name = String::from_utf8_lossy(&name.bytes()).into_owned();
        Some(match self.association() {
            Some(association) => association.offset_get(&name),
            None => Ok(Value::Null),
        })
    }

    fn offset_exists(&self, offset: &Value) -> Option<Outcome<bool>> {
        let name = Key::from_value(offset)?;
        let is_set = self.get(&name).is_some_and(|value| !value.is_null());
        let name = String::from_utf8_lossy(&name.bytes()).into_owned();
        let association = || self.association()?.offset_exists(&name).then_some(());
        Some(Ok(is_set || association().is_some()))
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Outcome<()>> {
        let Some(name) = offset.and_then(Key::from_value) else {
            let message = "Cannot append a property to a mapping";
            return Some(Err(Thrown::new("Error", message, 0)));
        };
        Some(self.set(&name, value))
    }

    fn offset_unset(&self, offset: &Value) -> Option<Outcome<()>> {
        Some(self.set(&Key::from_value(offset)?, Value::Null))
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase()).transpose()
    }
}

/// The objects of the ORM that a value of this module stands for.
pub(crate) fn plain(value: &Value) -> Value {
    match value {
        Value::Object(object) => plain_object(object).unwrap_or_else(|| value.clone()),
        Value::Array(array) => {
            let mut elements = PhpArray::new();
            for (key, element) in array.iter() {
                elements.insert(key.clone(), plain(element));
            }
            elements.into()
        }
        value => value.clone(),
    }
}

fn plain_object(object: &Object) -> Option<Value> {
    Some(object.downcast_ref::<MappingObject>()?.value())
}
