//! The entity manager.
//!
//! Upstream: doctrine/orm src/EntityManager.php

use std::sync::Arc;

use php_class::{Outcome, Php as _, construct};
use php2rs_compatibility_tools::value::{Object, Thrown, Value};
use php2rs_doctrine_dbal::LockMode;
use php2rs_doctrine_orm::entity_manager_interface::{EntityManagerInterface, object_manager_of};
use php2rs_doctrine_orm::run_now::run_now;
use symfony_doctrine_bridge::form::values::{ENTITY_MANAGER, ObjectManagerObject};

use crate::arguments::{array, object, optional_int, text, value};
use crate::{
    add_methods, configuration, connection, expr, metadata, query, query_builder, unit_of_work,
};

/// `LockMode::OPTIMISTIC`.
pub const OPTIMISTIC: i64 = 1;
/// `LockMode::PESSIMISTIC_WRITE`.
pub const PESSIMISTIC_WRITE: i64 = 4;

/// The entity manager as a PHP value.
pub fn object_of(manager: &Arc<dyn EntityManagerInterface>) -> Value {
    ObjectManagerObject::value(&object_manager_of(Arc::clone(manager)))
}

/// The entity manager of a PHP value.
pub(crate) fn manager_of(object: &Object) -> Outcome<Arc<dyn EntityManagerInterface>> {
    let value = Value::Object(Arc::clone(object));
    ObjectManagerObject::entity_manager_of(&value)
        .ok_or_else(|| Thrown::new("TypeError", "This is not an entity manager", 0))
}

/// `$lockMode`: a case of the enum or its number.
fn lock_mode(value: &Value) -> Outcome<Option<LockMode>> {
    let number = match value {
        Value::Null => return Ok(Some(LockMode::None)),
        Value::Object(_) => value.get("value")?.int(),
        value => value.int(),
    };
    Ok(Some(match number {
        OPTIMISTIC => LockMode::Optimistic,
        2 => LockMode::PessimisticRead,
        PESSIMISTIC_WRITE => LockMode::PessimisticWrite,
        _ => LockMode::None,
    }))
}

/// `$repositoryFactory->getRepository()`: an object of the repository class
/// of the entity, or the service that the repository is.
fn get_repository(this: &Object, arguments: &[Value]) -> Outcome {
    let repository = manager_of(this)?.get_repository(&text(arguments, 0)?)?;
    if let Some(object) = repository.get_object() {
        return Ok(object.clone());
    }
    let class = metadata::object_of(Arc::clone(repository.get_class_metadata()));
    let this = Value::Object(Arc::clone(this));
    construct(repository.get_repository_class(), &[&this, &class])
}

fn find(this: &Object, arguments: &[Value]) -> Outcome {
    let found = run_now(manager_of(this)?.find_with_lock(
        &text(arguments, 0)?,
        value(arguments, 1),
        lock_mode(&value(arguments, 2))?,
        arguments.get(3).filter(|value| !value.is_null()).cloned(),
    ))?;
    Ok(found.map_or(Value::Null, Value::Object))
}

fn lock(this: &Object, arguments: &[Value]) -> Outcome {
    let entity = object(arguments, 0, "lock")?;
    let mode = lock_mode(&value(arguments, 1))?.unwrap_or(LockMode::None);
    let version = arguments.get(2).filter(|value| !value.is_null()).cloned();
    run_now(manager_of(this)?.lock(&entity, mode, version.as_ref()))?;
    Ok(Value::Null)
}

/// `$func($em)` in a transaction, which the manager flushes and commits.
fn wrap_in_transaction(this: &Object, arguments: &[Value]) -> Outcome {
    let manager = manager_of(this)?;
    run_now(manager.begin_transaction())?;
    let result = value(arguments, 0)
        .run(&[&Value::Object(Arc::clone(this))])
        .and_then(|result| {
            run_now(manager.flush())?;
            run_now(manager.commit())?;
            Ok(result)
        });
    if result.is_err() {
        manager.close();
        run_now(manager.rollback())?;
    }
    result
}

/// A method without a result.
fn done(result: Outcome<()>) -> Outcome {
    result.map(|()| Value::Null)
}

pub(crate) fn declare() {
    add_methods(
        ENTITY_MANAGER,
        &[
            ("getRepository", get_repository),
            ("find", find),
            ("lock", lock),
            ("wrapInTransaction", wrap_in_transaction),
            ("getUnitOfWork", |this, _| {
                Ok(unit_of_work::object_of(manager_of(this)?))
            }),
            ("getConnection", |this, _| {
                Ok(connection::object_of(manager_of(this)?))
            }),
            ("getConfiguration", |this, _| {
                Ok(configuration::configuration(manager_of(this)?))
            }),
            ("getMetadataFactory", |this, _| {
                Ok(configuration::factory(manager_of(this)?))
            }),
            ("getExpressionBuilder", |_, _| Ok(expr::object())),
            ("getClassMetadata", |this, arguments| {
                let class = manager_of(this)?.get_class_metadata(&text(arguments, 0)?)?;
                Ok(metadata::object_of(class))
            }),
            ("getReference", |this, arguments| {
                let manager = manager_of(this)?;
                let id = value(arguments, 1);
                let found = run_now(manager.get_reference(&text(arguments, 0)?, id))?;
                Ok(found.map_or(Value::Null, Value::Object))
            }),
            ("createQueryBuilder", |this, _| {
                Ok(query_builder::object_of(&manager_of(this)?))
            }),
            ("createQuery", |this, arguments| {
                let dql = text(arguments, 0)?;
                Ok(query::object_of(manager_of(this)?.create_query(&dql)))
            }),
            ("persist", |this, arguments| {
                done(manager_of(this)?.persist(&object(arguments, 0, "persist")?))
            }),
            ("remove", |this, arguments| {
                let entity = object(arguments, 0, "remove")?;
                done(run_now(manager_of(this)?.remove(&entity)))
            }),
            ("refresh", |this, arguments| {
                let entity = object(arguments, 0, "refresh")?;
                let mode = lock_mode(&value(arguments, 1))?;
                done(run_now(manager_of(this)?.refresh_with_lock(&entity, mode)))
            }),
            ("detach", |this, arguments| {
                done(manager_of(this)?.detach(&object(arguments, 0, "detach")?))
            }),
            ("contains", |this, arguments| {
                let entity = object(arguments, 0, "contains")?;
                Ok(manager_of(this)?.contains(&entity)?.into())
            }),
            ("initializeObject", |this, arguments| {
                let entity = object(arguments, 0, "initializeObject")?;
                done(run_now(manager_of(this)?.initialize_object(&entity)))
            }),
            ("isUninitializedObject", |this, arguments| {
                let value = value(arguments, 0);
                Ok(manager_of(this)?.is_uninitialized_object(&value).into())
            }),
            ("flush", |this, _| done(run_now(manager_of(this)?.flush()))),
            ("clear", |this, _| done(manager_of(this)?.clear())),
            ("isOpen", |this, _| Ok(manager_of(this)?.is_open().into())),
            ("close", |this, _| {
                manager_of(this)?.close();
                Ok(Value::Null)
            }),
            ("beginTransaction", |this, _| {
                done(run_now(manager_of(this)?.begin_transaction()))
            }),
            ("commit", |this, _| {
                done(run_now(manager_of(this)?.commit()))
            }),
            ("rollback", |this, _| {
                done(run_now(manager_of(this)?.rollback()))
            }),
        ],
    );
}

/// `findBy($criteria, $orderBy, $limit, $offset)` of an entity class.
pub(crate) fn find_by(
    manager: &Arc<dyn EntityManagerInterface>,
    class: &str,
    arguments: &[Value],
) -> Outcome {
    let order = crate::arguments::optional_array(arguments, 1);
    let found = run_now(manager.get_repository(class)?.find_by(
        &array(arguments, 0),
        order.as_ref(),
        optional_int(arguments, 2),
        optional_int(arguments, 3),
    ))?;
    let found = found.into_iter().map(Value::Object);
    Ok(php2rs_compatibility_tools::value::PhpArray::list(found).into())
}
