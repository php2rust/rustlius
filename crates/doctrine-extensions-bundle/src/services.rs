//! The listeners as services.
//!
//! Upstream: none

use std::any::Any;
use std::sync::Arc;

use doctrine_extensions::loggable::listener::{self as loggable, LoggableListener};
use doctrine_extensions::sluggable::{self, SluggableListener};
use doctrine_extensions::sortable::{self, SortableListener};
use doctrine_extensions::timestampable::{self, TimestampableListener};
use doctrine_extensions::tree::{self, TreeListener};
use package_bundle::service::add_class;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_doctrine_event_manager::EventListener;
use php2rs_doctrine_persistence::event::{EventListenerMethod, EventListenerObject};
use symfony_dependency_injection::class_metadata::ClassRegistry;

const INTERFACES: &[&str] = &["Doctrine\\Common\\EventSubscriber"];

/// The mapping files are the only source, and the process keeps what it read,
/// so that a cache and a reader of attributes have no use.
const SET_CACHE: EventListenerMethod = ("setCacheItemPool", |_, _| Ok(Value::Null));
const SET_READER: EventListenerMethod = ("setAnnotationReader", |_, _| Ok(Value::Null));

const METHODS: &[EventListenerMethod] = &[SET_CACHE, SET_READER];

const SORTABLE: &[EventListenerMethod] = &[
    SET_CACHE,
    SET_READER,
    ("reset", |listener, _| {
        with(listener, |listener: &SortableListener| {
            listener.reset();
            Ok(())
        })
    }),
];

const TIMESTAMPABLE: &[EventListenerMethod] = &[
    SET_CACHE,
    SET_READER,
    ("setClock", |listener, arguments| {
        with(listener, |listener: &TimestampableListener| {
            if let [clock, ..] = arguments {
                listener.set_clock(clock.clone());
            }
            Ok(())
        })
    }),
];

const LOGGABLE: &[EventListenerMethod] = &[
    SET_CACHE,
    SET_READER,
    ("setActorProvider", |listener, arguments| {
        with(listener, |listener: &LoggableListener| {
            if let [provider, ..] = arguments {
                listener.set_actor_provider(provider.clone());
            }
            Ok(())
        })
    }),
    ("setUsername", |listener, arguments| {
        with(listener, |listener: &LoggableListener| {
            listener.set_username(arguments.first().unwrap_or(&Value::Null))
        })
    }),
];

/// A method that gives nothing back.
fn with<T: 'static>(
    listener: &dyn EventListener,
    body: impl FnOnce(&T) -> Result<(), Thrown>,
) -> Result<Value, Thrown> {
    if let Some(listener) = (listener as &dyn Any).downcast_ref() {
        body(listener)?;
    }
    Ok(Value::Null)
}

/// Gives the classes of the listeners their constructors.
pub fn register_classes(classes: &mut ClassRegistry) {
    add::<TimestampableListener>(classes, timestampable::CLASS, TIMESTAMPABLE);
    add::<SortableListener>(classes, sortable::CLASS, SORTABLE);
    add::<SluggableListener>(classes, sluggable::CLASS, METHODS);
    add::<TreeListener>(classes, tree::CLASS, METHODS);
    add::<LoggableListener>(classes, loggable::CLASS, LOGGABLE);
}

fn add<T: EventListener + Default>(
    classes: &mut ClassRegistry,
    class: &'static str,
    methods: &'static [EventListenerMethod],
) {
    add_class(classes, class, &[], move |_| {
        let listener = Arc::new(T::default());
        Ok(EventListenerObject::with_methods(
            class, INTERFACES, listener, methods,
        ))
    });
}
