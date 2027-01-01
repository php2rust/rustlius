//! The listeners for the event manager, which calls a method by its name.
//!
//! Upstream: none

use std::any::{Any, type_name};

use php_class::Outcome;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_event_manager::{EventArgs, EventListener, ListenerError, undefined_method};

use crate::loggable::listener::{self as loggable, LoggableListener};
use crate::sluggable::{self, SluggableListener};
use crate::sortable::{self, SortableListener};
use crate::timestampable::{self, TimestampableListener};
use crate::tree::{self, TreeListener};

/// The argument of an event, as the type that the method takes.
fn typed<A: EventArgs>(args: &dyn EventArgs) -> Outcome<&A> {
    (args as &dyn Any).downcast_ref().ok_or_else(|| {
        let message = format!("Argument #1 must be of type {}", type_name::<A>());
        Thrown::new("TypeError", message, 0)
    })
}

/// The events of a listener and its methods for them. The events after `;`
/// do nothing.
macro_rules! event_listener {
    ($listener:ty, $class:expr, { $($event:literal => $method:ident,)+ ; $($idle:literal)* }) => {
        impl EventListener for $listener {
            fn call(&self, event: &str, args: &dyn EventArgs) -> Result<(), ListenerError> {
                let result = match event {
                    $($event => typed(args).and_then(|args| self.$method(args)),)+
                    $($idle => Ok(()),)*
                    _ => return Err(undefined_method($class, event)),
                };
                result.map_err(|error| Box::new(error) as ListenerError)
            }

            fn class(&self) -> &str {
                $class
            }
        }
    };
}

event_listener!(TimestampableListener, timestampable::CLASS, {
    "loadClassMetadata" => load_class_metadata,
    "prePersist" => pre_persist,
    "onFlush" => on_flush,
    ;
});

event_listener!(SortableListener, sortable::CLASS, {
    "loadClassMetadata" => load_class_metadata,
    "onFlush" => on_flush,
    "prePersist" => pre_persist,
    "postPersist" => after,
    "postRemove" => after,
    "preUpdate" => pre_update,
    "postFlush" => post_flush,
    ;
});

event_listener!(TreeListener, tree::CLASS, {
    "loadClassMetadata" => load_class_metadata,
    "onFlush" => on_flush,
    "postPersist" => post_persist,
    ;
    "prePersist" "preRemove" "preUpdate" "postUpdate" "postRemove"
});

event_listener!(LoggableListener, loggable::CLASS, {
    "loadClassMetadata" => load_class_metadata,
    "onFlush" => on_flush,
    "postPersist" => post_persist,
    ;
});

event_listener!(SluggableListener, sluggable::CLASS, {
    "loadClassMetadata" => load_class_metadata,
    ;
    "prePersist" "onFlush"
});
