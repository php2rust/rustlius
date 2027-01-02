//! The arguments of an event of the ORM as a PHP object, for a listener that
//! is a [`crate::Class`].
//!
//! Upstream: doctrine/orm src/Event/PreUpdateEventArgs.php src/Event/OnFlushEventArgs.php
//! Upstream: doctrine/persistence src/Persistence/Event/LifecycleEventArgs.php

use std::any::Any;
use std::sync::{Arc, PoisonError, RwLock};

use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value, ops};
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_doctrine_orm::entity_manager_interface::{EntityManagerInterface, object_manager_of};
use php2rs_doctrine_orm::event::{
    LifecycleEventArgs, ManagerEventArgs, PRE_UPDATE_EVENT_ARGS, PreUpdateEventArgs,
};
use symfony_doctrine_bridge::form::values::ObjectManagerObject;

const LIFECYCLE: &str = "Doctrine\\Persistence\\Event\\LifecycleEventArgs";
const MANAGER: &str = "Doctrine\\Persistence\\Event\\ManagerEventArgs";

#[derive(Debug)]
struct ArgumentsObject {
    class: &'static str,
    manager: Value,
    entity: Option<Object>,
    /// The changes of an update.
    changes: Option<PhpArray>,
}

/// Gives the PHP value of event arguments that this crate does not know.
pub type Converter = fn(&dyn EventArgs) -> Option<Value>;

static CONVERTERS: RwLock<Vec<Converter>> = RwLock::new(Vec::new());

/// Adds event arguments that a listener gets as a PHP object.
pub fn register_arguments(converter: Converter) {
    let mut converters = CONVERTERS.write().unwrap_or_else(PoisonError::into_inner);
    if !converters
        .iter()
        .any(|&known| std::ptr::fn_addr_eq(known, converter))
    {
        converters.push(converter);
    }
}

/// The value of a registered converter.
fn converted(event: &dyn EventArgs) -> Option<Value> {
    let converters = CONVERTERS.read().unwrap_or_else(PoisonError::into_inner);
    converters.iter().find_map(|converter| converter(event))
}

/// The arguments as a PHP value. An update that a listener makes with
/// `setNewValue()` is not possible here: the listener sets the value of the
/// entity and computes the changes again.
pub fn value_of(event: &dyn EventArgs) -> Value {
    if let Some(value) = converted(event) {
        return value;
    }
    let event: &dyn Any = event;
    let made = if let Some(event) = event.downcast_ref::<LifecycleEventArgs>() {
        ArgumentsObject {
            class: event.class(),
            manager: manager(event.get_object_manager()),
            entity: Some(Arc::clone(event.get_object())),
            changes: None,
        }
    } else if let Some(event) = event.downcast_ref::<PreUpdateEventArgs>() {
        ArgumentsObject {
            class: PRE_UPDATE_EVENT_ARGS,
            manager: manager(event.get_object_manager()),
            entity: Some(Arc::clone(event.get_object())),
            changes: Some(event.get_entity_change_set()),
        }
    } else if let Some(event) = event.downcast_ref::<ManagerEventArgs>() {
        ArgumentsObject {
            class: event.class(),
            manager: manager(event.get_object_manager()),
            entity: None,
            changes: None,
        }
    } else {
        return Value::Null;
    };
    Value::new_object(made)
}

fn manager(manager: &Arc<dyn EntityManagerInterface>) -> Value {
    ObjectManagerObject::value(&object_manager_of(Arc::clone(manager)))
}

impl PhpObject for ArgumentsObject {
    fn class(&self) -> &str {
        self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        let parent = if self.entity.is_some() {
            LIFECYCLE
        } else {
            MANAGER
        };
        // `OnClearEventArgs` of the ORM extends that of the persistence package.
        let base = self.class.replace("\\ORM\\", "\\Persistence\\");
        class.eq_ignore_ascii_case(self.class)
            || class.eq_ignore_ascii_case(&base)
            || class.eq_ignore_ascii_case(parent)
            || class.eq_ignore_ascii_case("Doctrine\\Common\\EventArgs")
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let change = |index: i64| {
            let field = ops::to_string(arguments.first()?).ok()?;
            let change = self
                .changes
                .as_ref()?
                .get(&(&*field.to_string_lossy()).into())?;
            match change {
                Value::Array(change) => change.get(&index.into()).cloned(),
                _ => None,
            }
        };
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getobjectmanager" | "getentitymanager" => self.manager.clone(),
            "getobject" => Value::Object(Arc::clone(self.entity.as_ref()?)),
            "getentitychangeset" => self.changes.clone()?.into(),
            "haschangedfield" => {
                self.changes.as_ref()?;
                change(0).is_some().into()
            }
            "getoldvalue" => change(0)?,
            "getnewvalue" => change(1)?,
            _ => return None,
        }))
    }
}
