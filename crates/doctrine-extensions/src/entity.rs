//! An entity together with its metadata.
//!
//! Upstream: gedmo/doctrine-extensions src/Tool/Wrapper/EntityWrapper.php

use std::sync::Arc;

use php_class::Outcome;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, ops};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::internal::object_id;
use php2rs_doctrine_orm::mapping::ClassMetadata;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_orm::unit_of_work::UnitOfWork;

/// `EntityWrapper`.
pub(crate) struct Entity<'a> {
    pub manager: &'a Arc<dyn EntityManagerInterface>,
    pub class: Arc<ClassMetadata>,
    pub object: Object,
}

impl<'a> Entity<'a> {
    pub fn new(manager: &'a Arc<dyn EntityManagerInterface>, object: &Object) -> Outcome<Self> {
        Ok(Self {
            manager,
            class: manager.get_class_metadata(object.class())?,
            object: Arc::clone(object),
        })
    }

    pub fn unit(&self) -> &UnitOfWork {
        self.manager.get_unit_of_work()
    }

    /// `initialize()`: loads an entity that is only a reference.
    fn initialize(&self) -> Outcome<()> {
        let value = Value::Object(Arc::clone(&self.object));
        if self.manager.is_uninitialized_object(&value) {
            run_now(self.manager.initialize_object(&self.object))?;
        }
        Ok(())
    }

    /// `getPropertyValue()`.
    pub fn get(&self, field: &str) -> Outcome {
        self.initialize()?;
        self.class.read().get_field_value(&self.object, field)
    }

    /// `setPropertyValue()`.
    pub fn set(&self, field: &str, value: Value) -> Outcome<()> {
        self.initialize()?;
        self.class
            .read()
            .set_field_value(&self.object, field, value)
    }

    /// Sets a value that the database has already.
    pub fn set_stored(&self, field: &str, value: Value) -> Outcome<()> {
        self.set(field, value.clone())?;
        self.set_original(field, value);
        Ok(())
    }

    /// `setOriginalEntityProperty()`.
    pub fn set_original(&self, field: &str, value: Value) {
        self.unit()
            .set_original_entity_property(object_id(&self.object), field, value);
    }

    /// `recomputeSingleEntityChangeSet()`.
    pub fn recompute(&self) -> Outcome<()> {
        self.unit()
            .recompute_single_entity_change_set(&self.class, &self.object)
    }

    /// `getIdentifier(false)`: all values of the identifier.
    pub fn identifiers(&self) -> Outcome<PhpArray> {
        if self.unit().is_in_identity_map(&self.object)? {
            self.unit().get_entity_identifier(&self.object)
        } else {
            self.class.read().get_identifier_values(&self.object)
        }
    }

    /// `getIdentifier()`: its first value.
    pub fn identifier(&self) -> Outcome {
        let values = self.identifiers()?;
        Ok(values.first().map_or(Value::Null, |(_, id)| id.clone()))
    }

    /// `getIdentifier(false, true)`: the identifier as one text.
    pub fn flat_identifier(&self) -> Outcome {
        let identifiers = self.identifiers()?;
        if identifiers.is_empty() {
            return Ok(Value::Null);
        }
        let mut texts = Vec::new();
        for id in identifiers.values() {
            let id = match id {
                Value::Object(object) if !self.manager.is_transient(object.class())? => {
                    Self::new(self.manager, object)?.flat_identifier()?
                }
                id => id.clone(),
            };
            texts.push(ops::to_string(&id)?.to_string_lossy().into_owned());
        }
        Ok(texts.join(" ").into())
    }
}

/// `$changeSet[$field]`: the old and the new value.
pub(crate) fn change(changes: &PhpArray, field: &str) -> Option<(Value, Value)> {
    let Some(Value::Array(pair)) = changes.get(&field.into()) else {
        return None;
    };
    let value = |index: i64| pair.get(&index.into()).cloned().unwrap_or(Value::Null);
    Some((value(0), value(1)))
}
