//! The unit of work of an entity manager.
//!
//! Upstream: doctrine/orm src/UnitOfWork.php

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Value};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::internal::object_id;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_orm::unit_of_work::UnitOfWork;

use crate::arguments::{array, object, text, value};
use crate::{add_methods, metadata};

const CLASS: &str = "Doctrine\\ORM\\UnitOfWork";

struct UnitOfWorkObject(Arc<dyn EntityManagerInterface>);

impl fmt::Debug for UnitOfWorkObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(CLASS)
    }
}

impl PhpObject for UnitOfWorkObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

pub(crate) fn object_of(manager: Arc<dyn EntityManagerInterface>) -> Value {
    Value::new_object(UnitOfWorkObject(manager))
}

fn unit(this: &Object) -> &UnitOfWork {
    #[expect(
        clippy::expect_used,
        reason = "the methods are registered for this class only"
    )]
    let unit = this
        .downcast_ref::<UnitOfWorkObject>()
        .expect("a unit of work");
    unit.0.get_unit_of_work()
}

fn list(entities: Vec<Object>) -> Value {
    PhpArray::list(entities.into_iter().map(Value::Object)).into()
}

/// `array<class-string, array<string, object>>`.
fn identity_map(unit: &UnitOfWork) -> Value {
    let mut map = PhpArray::new();
    for (class, entities) in unit.get_identity_map() {
        let mut found = PhpArray::new();
        for (id, entity) in entities {
            found.insert(id.as_str(), Value::Object(entity));
        }
        map.insert(class.as_str(), found.into());
    }
    map.into()
}

pub(crate) fn declare() {
    add_methods(
        CLASS,
        &[
            ("getScheduledEntityInsertions", |this, _| {
                Ok(list(unit(this).get_scheduled_entity_insertions()))
            }),
            ("getScheduledEntityUpdates", |this, _| {
                Ok(list(unit(this).get_scheduled_entity_updates()))
            }),
            ("getScheduledEntityDeletions", |this, _| {
                Ok(list(unit(this).get_scheduled_entity_deletions()))
            }),
            ("getIdentityMap", |this, _| Ok(identity_map(unit(this)))),
            ("getEntityChangeSet", |this, arguments| {
                let entity = object(arguments, 0, "getEntityChangeSet")?;
                Ok(unit(this).get_entity_change_set(&entity).into())
            }),
            ("getOriginalEntityData", |this, arguments| {
                let entity = object(arguments, 0, "getOriginalEntityData")?;
                Ok(unit(this).get_original_entity_data(&entity).into())
            }),
            ("setOriginalEntityData", |this, arguments| {
                let entity = object(arguments, 0, "setOriginalEntityData")?;
                unit(this).set_original_entity_data(&entity, array(arguments, 1));
                Ok(Value::Null)
            }),
            ("setOriginalEntityProperty", |this, arguments| {
                let entity = object(arguments, 0, "setOriginalEntityProperty")?;
                unit(this).set_original_entity_property(
                    object_id(&entity),
                    &text(arguments, 1)?,
                    value(arguments, 2),
                );
                Ok(Value::Null)
            }),
            ("recomputeSingleEntityChangeSet", |this, arguments| {
                let class = metadata::metadata_of(&value(arguments, 0))?;
                let entity = object(arguments, 1, "recomputeSingleEntityChangeSet")?;
                unit(this).recompute_single_entity_change_set(&class, &entity)?;
                Ok(Value::Null)
            }),
            ("computeChangeSet", |this, arguments| {
                let class = metadata::metadata_of(&value(arguments, 0))?;
                let entity = object(arguments, 1, "computeChangeSet")?;
                run_now(unit(this).compute_change_set(&class, &entity))?;
                Ok(Value::Null)
            }),
            ("computeChangeSets", |this, _| {
                run_now(unit(this).compute_change_sets())?;
                Ok(Value::Null)
            }),
            ("getEntityState", |this, arguments| {
                let entity = object(arguments, 0, "getEntityState")?;
                let state = match arguments.get(1) {
                    None | Some(Value::Null) => run_now(unit(this).get_entity_state(&entity))?,
                    Some(assume) => {
                        let assume = php2rs_compatibility_tools::value::ops::to_int(assume);
                        unit(this).get_entity_state_or(&entity, i32::try_from(assume).unwrap_or(0))
                    }
                };
                Ok(i64::from(state).into())
            }),
            ("isInIdentityMap", |this, arguments| {
                let entity = object(arguments, 0, "isInIdentityMap")?;
                Ok(unit(this).is_in_identity_map(&entity)?.into())
            }),
            ("isScheduledForInsert", |this, arguments| {
                let entity = object(arguments, 0, "isScheduledForInsert")?;
                Ok(unit(this).is_scheduled_for_insert(&entity).into())
            }),
            ("isScheduledForDelete", |this, arguments| {
                let entity = object(arguments, 0, "isScheduledForDelete")?;
                Ok(unit(this).is_scheduled_for_delete(&entity).into())
            }),
            ("getEntityIdentifier", |this, arguments| {
                let entity = object(arguments, 0, "getEntityIdentifier")?;
                Ok(unit(this).get_entity_identifier(&entity)?.into())
            }),
        ],
    );
    declare_changes();
}

/// The functions for one entity: its state, and what the next flush does.
fn declare_changes() {
    add_methods(
        CLASS,
        &[
            ("getSingleIdentifierValue", |this, arguments| {
                let entity = object(arguments, 0, "getSingleIdentifierValue")?;
                unit(this).get_single_identifier_value(&entity)
            }),
            ("isScheduledForUpdate", |this, arguments| {
                let entity = object(arguments, 0, "isScheduledForUpdate")?;
                Ok(unit(this).is_scheduled_for_update(&entity).into())
            }),
            ("isEntityScheduled", |this, arguments| {
                let entity = object(arguments, 0, "isEntityScheduled")?;
                Ok(unit(this).is_entity_scheduled(&entity).into())
            }),
            ("isUninitializedObject", |this, arguments| {
                Ok(unit(this)
                    .is_uninitialized_object(&value(arguments, 0))
                    .into())
            }),
            ("initializeObject", |this, arguments| {
                let entity = object(arguments, 0, "initializeObject")?;
                run_now(unit(this).initialize_object(&entity))?;
                Ok(Value::Null)
            }),
            ("removeFromIdentityMap", |this, arguments| {
                let entity = object(arguments, 0, "removeFromIdentityMap")?;
                Ok(unit(this).remove_from_identity_map(&entity)?.into())
            }),
            ("tryGetById", |this, arguments| {
                let found = match value(arguments, 0) {
                    Value::Array(id) => unit(this).try_get_by_id(&id, &text(arguments, 1)?),
                    id => unit(this).try_get_by_id(&PhpArray::list([id]), &text(arguments, 1)?),
                };
                Ok(found.map_or(Value::Bool(false), Value::Object))
            }),
            ("scheduleForUpdate", |this, arguments| {
                let entity = object(arguments, 0, "scheduleForUpdate")?;
                unit(this).schedule_for_update(&entity)?;
                Ok(Value::Null)
            }),
            ("scheduleForDelete", |this, arguments| {
                let entity = object(arguments, 0, "scheduleForDelete")?;
                unit(this).schedule_for_delete(&entity)?;
                Ok(Value::Null)
            }),
            ("scheduleExtraUpdate", |this, arguments| {
                let entity = object(arguments, 0, "scheduleExtraUpdate")?;
                unit(this).schedule_extra_update(&entity, array(arguments, 1));
                Ok(Value::Null)
            }),
            ("propertyChanged", |this, arguments| {
                let entity = object(arguments, 0, "propertyChanged")?;
                let (old, new) = (value(arguments, 2), value(arguments, 3));
                unit(this).property_changed(&entity, &text(arguments, 1)?, old, new)?;
                Ok(Value::Null)
            }),
            ("size", |this, _| {
                Ok(i64::try_from(unit(this).size()).unwrap_or(i64::MAX).into())
            }),
        ],
    );
}
