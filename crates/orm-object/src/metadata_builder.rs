//! `ClassMetadataBuilder`, for the changes that need no other builder.
//!
//! Upstream: doctrine/orm src/Mapping/Builder/ClassMetadataBuilder.php

use std::fmt;
use std::sync::Arc;

use php_class::{Outcome, php, register_constructor};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use php2rs_doctrine_orm::mapping::builder::ClassMetadataBuilder;

use crate::arguments::{array, text, value};
use crate::connection::texts;
use crate::metadata;

const CLASS: &str = "Doctrine\\ORM\\Mapping\\Builder\\ClassMetadataBuilder";

/// The methods give `$this`, so that the object has its own address.
struct BuilderObject(Arc<ClassMetadataBuilder>);

impl fmt::Debug for BuilderObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(CLASS)
    }
}

pub(crate) fn declare() {
    register_constructor(CLASS, |arguments| {
        let class = metadata::metadata_of(arguments.first().copied().unwrap_or(&Value::Null))?;
        let builder = Arc::new(ClassMetadataBuilder::new(class));
        Ok(Value::new_object(BuilderObject(builder)))
    });
}

impl BuilderObject {
    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let builder = &self.0;
        let columns = || texts(&php::values(&value(arguments, 0))?);
        match name {
            "getclassmetadata" => {
                let class = Arc::clone(builder.get_class_metadata());
                return Ok(Some(metadata::object_of(class)));
            }
            "addindex" | "adduniqueconstraint" => {
                let columns = columns()?;
                let columns: Vec<&str> = columns.iter().map(String::as_str).collect();
                let index = text(arguments, 1)?;
                if name == "addindex" {
                    builder.add_index(&columns, &index);
                } else {
                    builder.add_unique_constraint(&columns, &index);
                }
            }
            "setmappedsuperclass" => drop(builder.set_mapped_super_class()),
            "setembeddable" => drop(builder.set_embeddable()),
            "setreadonly" => drop(builder.set_read_only()),
            "settable" => drop(builder.set_table(&text(arguments, 0)?)),
            "setcustomrepositoryclass" => {
                builder.set_custom_repository_class(&text(arguments, 0)?);
            }
            "addlifecycleevent" => {
                builder.add_lifecycle_event(&text(arguments, 0)?, &text(arguments, 1)?)?;
            }
            "addfield" => {
                let mut mapping = PhpArray::new();
                mapping.insert("fieldName", text(arguments, 0)?.into());
                mapping.insert("type", text(arguments, 1)?.into());
                for (key, option) in array(arguments, 2).iter() {
                    mapping.insert(key.clone(), option.clone());
                }
                builder.get_class_metadata().write().map_field(mapping)?;
            }
            _ => return Ok(None),
        }
        Ok(Some(Value::new_object(Self(Arc::clone(builder)))))
    }
}

impl PhpObject for BuilderObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}
