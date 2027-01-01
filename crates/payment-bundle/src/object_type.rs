//! The column type `object`, which DBAL 4 does not have any more.
//!
//! Upstream: sylius/payment-bundle Doctrine/DBAL/Type/ObjectType.php

use std::sync::Arc;

use package_bundle::service::add_class;
use php2rs_compatibility_tools::value::constants::Registry;
use php2rs_compatibility_tools::value::serialize::{Classes, Unserializer, try_serialize};
use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value};
use php2rs_doctrine_dbal::Exception;
use php2rs_doctrine_dbal::platforms::AbstractPlatform;
use php2rs_doctrine_dbal::schema::TypeObject;
use php2rs_doctrine_dbal::types::{ConversionError, Type};
use symfony_dependency_injection::class_metadata::ClassRegistry;

const CLASS: &str = "Sylius\\Bundle\\PaymentBundle\\Doctrine\\DBAL\\Type\\ObjectType";

/// A value in the format of `serialize()`.
#[derive(Debug)]
pub struct ObjectType;

impl Type for ObjectType {
    fn class(&self) -> &'static str {
        CLASS
    }

    fn convert_to_database_value(
        &self,
        value: &Value,
        _platform: &dyn AbstractPlatform,
    ) -> Result<Value, ConversionError> {
        Ok(try_serialize(value)?.into())
    }

    fn convert_to_php_value(
        &self,
        value: &Value,
        _platform: &dyn AbstractPlatform,
    ) -> Result<Value, ConversionError> {
        let Some(text) = value
            .to_php_string()
            .filter(|_| !matches!(value, Value::Null))
        else {
            return Ok(Value::Null);
        };
        Unserializer::new(&Classes::new(), &Registry::default())
            .allow_all()
            .unserialize(text.as_bytes())?
            .ok_or_else(|| {
                Thrown::new("RuntimeException", "Could not unserialize object", 0).into()
            })
    }

    fn get_sql_declaration(
        &self,
        column: &PhpArray,
        platform: &dyn AbstractPlatform,
    ) -> Result<PhpString, Exception> {
        platform.get_clob_type_declaration_sql(column)
    }
}

/// Gives the class of the type its constructor.
pub(crate) fn register_class(classes: &mut ClassRegistry) {
    add_class(classes, CLASS, &[], |_| {
        Ok(TypeObject::value(Arc::new(ObjectType)))
    });
}
