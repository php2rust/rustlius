//! The metadata of an entity class.
//!
//! Upstream: doctrine/orm src/Mapping/ClassMetadata.php

use std::sync::Arc;

use php_class::{Outcome, Php as _};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_orm::mapping::ClassMetadata;
use php2rs_doctrine_orm::mapping::class_metadata::CLASS;

use crate::arguments::{array, object, text, value};

#[derive(Debug)]
struct MetadataObject(Arc<ClassMetadata>);

/// The metadata as a PHP value.
pub fn object_of(class: Arc<ClassMetadata>) -> Value {
    Value::new_object(MetadataObject(class))
}

/// The metadata of a PHP value.
pub fn metadata_of(value: &Value) -> Outcome<Arc<ClassMetadata>> {
    value
        .as_object()
        .and_then(|object| object.downcast_ref::<MetadataObject>())
        .map(|object| Arc::clone(&object.0))
        .ok_or_else(|| {
            let message = format!("This is not class metadata, but {}", value.debug_type());
            Thrown::new("TypeError", message, 0)
        })
}

fn list(names: impl IntoIterator<Item = String>) -> Value {
    PhpArray::list(names.into_iter().map(|name| Value::from(name.as_str()))).into()
}

impl MetadataObject {
    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let class = self.0.read();
        Ok(Some(match name {
            "getname" => class.name.as_str().into(),
            "gettablename" => class.get_table_name()?.as_str().into(),
            "getfieldnames" => list(class.get_field_names()),
            "getassociationnames" => list(class.get_association_names()),
            "getidentifier" | "getidentifierfieldnames" => list(class.identifier.clone()),
            "getsingleidentifierfieldname" => {
                class.get_single_identifier_field_name()?.as_str().into()
            }
            "isidentifier" => class.is_identifier(&text(arguments, 0)?).into(),
            "hasfield" => class.has_field(&text(arguments, 0)?).into(),
            "hasassociation" => class.has_association(&text(arguments, 0)?).into(),
            "issinglevaluedassociation" => class
                .is_single_valued_association(&text(arguments, 0)?)
                .into(),
            "iscollectionvaluedassociation" => class
                .is_collection_valued_association(&text(arguments, 0)?)
                .into(),
            "getassociationtargetclass" => class
                .get_association_target_class(&text(arguments, 0)?)?
                .as_str()
                .into(),
            "gettypeoffield" => class
                .get_type_of_field(&text(arguments, 0)?)
                .map_or(Value::Null, |kind| kind.as_str().into()),
            "getcolumnname" => class.get_column_name(&text(arguments, 0)?).as_str().into(),
            "getidentifiervalues" => class
                .get_identifier_values(&object(arguments, 0, "getIdentifierValues")?)?
                .into(),
            "getfieldvalue" => class.get_field_value(
                &object(arguments, 0, "getFieldValue")?,
                &text(arguments, 1)?,
            )?,
            "setfieldvalue" => {
                let entity = object(arguments, 0, "setFieldValue")?;
                class.set_field_value(&entity, &text(arguments, 1)?, value(arguments, 2))?;
                Value::Null
            }
            "maponetomany" | "mapmanytoone" | "mapmanytomany" | "maponetoone" => {
                drop(class);
                let mut class = self.0.write();
                let mapping = array(arguments, 0);
                match name {
                    "maponetomany" => class.map_one_to_many(mapping),
                    "mapmanytoone" => class.map_many_to_one(mapping),
                    "mapmanytomany" => class.map_many_to_many(mapping),
                    _ => class.map_one_to_one(mapping),
                }?;
                Value::Null
            }
            _ => return Ok(None),
        }))
    }
}

impl PhpObject for MetadataObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class.eq_ignore_ascii_case(CLASS)
            || class.eq_ignore_ascii_case("Doctrine\\Persistence\\Mapping\\ClassMetadata")
    }

    fn property(&self, name: &[u8]) -> Option<Value> {
        let name = std::str::from_utf8(name).ok()?;
        self.0.read().property_value(name)
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}

/// The name of the class of a PHP value that holds metadata.
pub(crate) fn name_of(value: &Value) -> Outcome<String> {
    value.call("getName", &[])?.text()
}
