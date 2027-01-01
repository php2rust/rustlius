//! The listeners as services.
//!
//! Upstream: none

use orm_listener::Listener;
use package_bundle::service::add_class;
use php2rs_compatibility_tools::value::Value;
use php2rs_doctrine_orm::event::LoadClassMetadataEventArgs;
use symfony_dependency_injection::class_metadata::ClassRegistry;

/// Gives the classes of the listeners their constructors.
pub fn register_classes(classes: &mut ClassRegistry) {
    for class in [
        "Gedmo\\Tree\\TreeListener",
        "Gedmo\\Sluggable\\SluggableListener",
        "Gedmo\\Timestampable\\TimestampableListener",
        "Gedmo\\Loggable\\LoggableListener",
        "Gedmo\\Sortable\\SortableListener",
    ] {
        add_class(classes, class, &[], move |_| {
            Ok(Listener::new(class)
                .on("loadClassMetadata", |_: &LoadClassMetadataEventArgs| Ok(()))
                .with_methods(&[
                    ("setCacheItemPool", |_, _| Ok(Value::Null)),
                    ("setAnnotationReader", |_, _| Ok(Value::Null)),
                    ("setClock", |_, _| Ok(Value::Null)),
                    ("setActorProvider", |_, _| Ok(Value::Null)),
                ]))
        });
    }
}
