//! The configuration of an entity manager, its mapping driver and its naming
//! strategy, and the metadata factory.
//!
//! Upstream: doctrine/orm src/Configuration.php src/Mapping/NamingStrategy.php
//! Upstream: doctrine/orm src/Mapping/ClassMetadataFactory.php

use std::fmt;
use std::sync::Arc;

use php_class::{Outcome, construct};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::mapping::NamingStrategy;
use php2rs_doctrine_persistence::mapping::driver::MappingDriver;
use php2rs_doctrine_persistence::mapping::{AbstractClassMetadataFactory as _, ReflectionService};

use crate::arguments::{optional_text, text, value};
use crate::metadata;

/// A service of the ORM as a PHP object: `$class` is its class, `$interface`
/// what it is `instanceof`.
macro_rules! service_object {
    ($name:ident($service:ty), $class:expr, $interfaces:expr) => {
        struct $name($service);

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str($class)
            }
        }

        impl PhpObject for $name {
            fn class(&self) -> &str {
                $class
            }

            fn properties(&self) -> PhpArray {
                PhpArray::new()
            }

            fn instance_of(&self, class: &str) -> bool {
                $interfaces.contains(&class)
            }

            fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
                self.call(&name.to_ascii_lowercase(), arguments).transpose()
            }
        }
    };
}

service_object!(
    ConfigurationObject(Arc<dyn EntityManagerInterface>),
    "Doctrine\\ORM\\Configuration",
    ["Doctrine\\DBAL\\Configuration"]
);
service_object!(
    FactoryObject(Arc<dyn EntityManagerInterface>),
    "Doctrine\\ORM\\Mapping\\ClassMetadataFactory",
    [
        "Doctrine\\Persistence\\Mapping\\AbstractClassMetadataFactory",
        "Doctrine\\Persistence\\Mapping\\ClassMetadataFactory"
    ]
);
service_object!(
    DriverObject(Arc<dyn MappingDriver>),
    "Doctrine\\Persistence\\Mapping\\Driver\\MappingDriverChain",
    ["Doctrine\\Persistence\\Mapping\\Driver\\MappingDriver"]
);
service_object!(
    NamingStrategyObject(Arc<dyn NamingStrategy>),
    "Doctrine\\ORM\\Mapping\\DefaultNamingStrategy",
    ["Doctrine\\ORM\\Mapping\\NamingStrategy"]
);
service_object!(
    ReflectionServiceObject(Arc<dyn ReflectionService>),
    "Doctrine\\Persistence\\Mapping\\RuntimeReflectionService",
    ["Doctrine\\Persistence\\Mapping\\ReflectionService"]
);

pub(crate) fn configuration(manager: Arc<dyn EntityManagerInterface>) -> Value {
    Value::new_object(ConfigurationObject(manager))
}

pub(crate) fn factory(manager: Arc<dyn EntityManagerInterface>) -> Value {
    Value::new_object(FactoryObject(manager))
}

fn service_of<'v, T: PhpObject>(value: &'v Value, interface: &str) -> Outcome<&'v T> {
    value
        .as_object()
        .and_then(|object| object.downcast_ref::<T>())
        .ok_or_else(|| {
            let message = format!("A {interface} is necessary, not {}", value.debug_type());
            Thrown::new("TypeError", message, 0)
        })
}

/// The naming strategy of a PHP value.
pub(crate) fn naming_strategy_of(value: &Value) -> Outcome<Arc<dyn NamingStrategy>> {
    let service: &NamingStrategyObject = service_of(value, "NamingStrategy")?;
    Ok(Arc::clone(&service.0))
}

/// The reflection service of a PHP value.
pub(crate) fn reflection_service_of(value: &Value) -> Outcome<Arc<dyn ReflectionService>> {
    let service: &ReflectionServiceObject = service_of(value, "ReflectionService")?;
    Ok(Arc::clone(&service.0))
}

fn list(names: impl IntoIterator<Item = String>) -> Value {
    PhpArray::list(names.into_iter().map(Value::from)).into()
}

impl ConfigurationObject {
    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let configuration = self.0.get_configuration();
        let optional = |name: Option<String>| name.map_or(Value::Null, Value::from);
        Ok(Some(match name {
            "getnamingstrategy" => {
                Value::new_object(NamingStrategyObject(configuration.get_naming_strategy()))
            }
            "getmetadatadriverimpl" => configuration
                .get_metadata_driver_impl()
                .map_or(Value::Null, |driver| {
                    Value::new_object(DriverObject(driver))
                }),
            "getdefaultrepositoryclassname" => {
                configuration.get_default_repository_class_name().into()
            }
            "getfilterclassname" => {
                optional(configuration.get_filter_class_name(&text(arguments, 0)?))
            }
            "getcustomstringfunction" => {
                optional(configuration.get_custom_string_function(&text(arguments, 0)?))
            }
            "getcustomnumericfunction" => {
                optional(configuration.get_custom_numeric_function(&text(arguments, 0)?))
            }
            "getcustomdatetimefunction" => {
                optional(configuration.get_custom_datetime_function(&text(arguments, 0)?))
            }
            "getdefaultqueryhints" => configuration.get_default_query_hints().into(),
            "getdefaultqueryhint" => configuration
                .get_default_query_hint(&text(arguments, 0)?)
                .unwrap_or(Value::Bool(false)),
            "setdefaultqueryhint" => {
                configuration.set_default_query_hint(&text(arguments, 0)?, value(arguments, 1));
                Value::Null
            }
            _ => return Ok(None),
        }))
    }
}

impl FactoryObject {
    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let factory = self.0.get_metadata_factory();
        let list = |classes: Vec<_>| {
            Value::from(PhpArray::list(classes.into_iter().map(metadata::object_of)))
        };
        Ok(Some(match name {
            "getreflectionservice" => {
                Value::new_object(ReflectionServiceObject(factory.get_reflection_service()))
            }
            "getmetadatafor" => {
                metadata::object_of(factory.get_metadata_for(&text(arguments, 0)?)?)
            }
            "hasmetadatafor" => factory.has_metadata_for(&text(arguments, 0)?).into(),
            "istransient" => factory.is_transient(&text(arguments, 0)?)?.into(),
            "getallmetadata" => list(factory.get_all_metadata()?),
            "getloadedmetadata" => {
                let loaded = factory.get_loaded_metadata();
                let mut classes = PhpArray::new();
                for (name, class) in loaded {
                    classes.insert(name.as_str(), metadata::object_of(class));
                }
                classes.into()
            }
            _ => return Ok(None),
        }))
    }
}

impl DriverObject {
    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        Ok(Some(match name {
            "getallclassnames" => list(self.0.get_all_class_names()?),
            "istransient" => self.0.is_transient(&text(arguments, 0)?)?.into(),
            "loadmetadataforclass" => {
                let class = metadata::metadata_of(&value(arguments, 1))?;
                self.0
                    .load_metadata_for_class(&text(arguments, 0)?, class.as_ref())?;
                Value::Null
            }
            _ => return Ok(None),
        }))
    }
}

impl NamingStrategyObject {
    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let text = |index| text(arguments, index);
        let strategy = &self.0;
        Ok(Some(
            match name {
                "classtotablename" => strategy.class_to_table_name(&text(0)?),
                "propertytocolumnname" => strategy.property_to_column_name(&text(0)?, &text(1)?),
                "embeddedfieldtocolumnname" => strategy.embedded_field_to_column_name(
                    &text(0)?,
                    &text(1)?,
                    &text(2)?,
                    &text(3)?,
                ),
                "referencecolumnname" => strategy.reference_column_name(),
                "joincolumnname" => strategy.join_column_name(&text(0)?, &text(1)?),
                "jointablename" => strategy.join_table_name(&text(0)?, &text(1)?, &text(2)?),
                "joinkeycolumnname" => strategy
                    .join_key_column_name(&text(0)?, optional_text(arguments, 1)?.as_deref()),
                _ => return Ok(None),
            }
            .into(),
        ))
    }
}

impl ReflectionServiceObject {
    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let class = text(arguments, 0)?;
        Ok(Some(match name {
            "getparentclasses" => list(self.0.get_parent_classes(&class)?),
            "getclassshortname" => self.0.get_class_short_name(&class)?.into(),
            "getclassnamespace" => self.0.get_class_namespace(&class)?.into(),
            "getclass" => construct("ReflectionClass", &[&class.into()])?,
            "haspublicmethod" => self
                .0
                .has_public_method(&class, &text(arguments, 1)?)
                .into(),
            _ => return Ok(None),
        }))
    }
}
