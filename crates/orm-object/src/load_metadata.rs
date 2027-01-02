//! The event that a listener uses to change the metadata of a class.
//!
//! Upstream: doctrine/orm src/Event/LoadClassMetadataEventArgs.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php_class::Outcome;
use php_class::event::register_arguments;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_doctrine_orm::event::LoadClassMetadataEventArgs;

use crate::{manager, metadata};

const CLASS: &str = "Doctrine\\ORM\\Event\\LoadClassMetadataEventArgs";
const PARENT: &str = "Doctrine\\Persistence\\Event\\LoadClassMetadataEventArgs";

struct LoadMetadataObject {
    class: Value,
    manager: Value,
}

impl fmt::Debug for LoadMetadataObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(CLASS)
    }
}

pub(crate) fn declare() {
    register_arguments(value_of);
}

fn value_of(event: &dyn EventArgs) -> Option<Value> {
    let event = (event as &dyn Any).downcast_ref::<LoadClassMetadataEventArgs>()?;
    Some(Value::new_object(LoadMetadataObject {
        class: metadata::object_of(Arc::clone(event.get_class_metadata())),
        manager: manager::object_of(event.get_entity_manager()),
    }))
}

impl PhpObject for LoadMetadataObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [PARENT, "Doctrine\\Common\\EventArgs"].contains(&class)
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Outcome> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getclassmetadata" => self.class.clone(),
            "getobjectmanager" | "getentitymanager" => self.manager.clone(),
            _ => return None,
        }))
    }
}
