//! The events of the schema tool, and the schema and the tables that a
//! listener can change.
//!
//! Upstream: doctrine/orm src/Tools/Event/GenerateSchemaTableEventArgs.php src/Tools/Event/GenerateSchemaEventArgs.php
//! Upstream: doctrine/dbal src/Schema/Schema.php src/Schema/Table.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php_class::event::register_arguments;
use php_class::{Outcome, php};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use php2rs_doctrine_dbal::Exception;
use php2rs_doctrine_dbal::schema::{Schema, Table};
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_doctrine_orm::exception::from_dbal;
use php2rs_doctrine_orm::tools::event::{GenerateSchemaEventArgs, GenerateSchemaTableEventArgs};

use crate::arguments::{array, optional_text, text, value};
use crate::connection::texts;
use crate::{manager, metadata};

const TABLE_EVENT: &str = "Doctrine\\ORM\\Tools\\Event\\GenerateSchemaTableEventArgs";
const SCHEMA_EVENT: &str = "Doctrine\\ORM\\Tools\\Event\\GenerateSchemaEventArgs";

/// The arguments of one of the two events.
#[derive(Debug, Clone)]
enum EventObject {
    Table(GenerateSchemaTableEventArgs),
    Schema(GenerateSchemaEventArgs),
}

pub(crate) fn declare() {
    register_arguments(value_of);
}

fn value_of(event: &dyn EventArgs) -> Option<Value> {
    let event: &dyn Any = event;
    let arguments = if let Some(event) = event.downcast_ref::<GenerateSchemaTableEventArgs>() {
        EventObject::Table(event.clone())
    } else {
        EventObject::Schema(event.downcast_ref::<GenerateSchemaEventArgs>()?.clone())
    };
    Some(Value::new_object(arguments))
}

impl EventObject {
    fn with_schema<R>(&self, change: impl FnOnce(&mut Schema) -> R) -> R {
        match self {
            Self::Table(event) => event.with_schema(change),
            Self::Schema(event) => event.with_schema(change),
        }
    }
}

impl PhpObject for EventObject {
    fn class(&self) -> &str {
        match self {
            Self::Table(_) => TABLE_EVENT,
            Self::Schema(_) => SCHEMA_EVENT,
        }
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class == "Doctrine\\Common\\EventArgs"
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Outcome> {
        Some(Ok(match (self, name.to_ascii_lowercase().as_str()) {
            (_, "getschema") => Value::new_object(SchemaObject(self.clone())),
            (Self::Table(event), "getclassmetadata") => {
                metadata::object_of(Arc::clone(event.get_class_metadata()))
            }
            (Self::Table(_), "getclasstable") => Value::new_object(TableObject {
                event: self.clone(),
                name: None,
            }),
            (Self::Schema(event), "getentitymanager") => {
                manager::object_of(event.get_entity_manager())
            }
            _ => return None,
        }))
    }
}

struct SchemaObject(EventObject);

impl fmt::Debug for SchemaObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.class())
    }
}

impl SchemaObject {
    fn table(&self, name: String) -> Value {
        Value::new_object(TableObject {
            event: self.0.clone(),
            name: Some(name),
        })
    }

    fn call(&self, method: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let name = || text(arguments, 0);
        Ok(Some(match method {
            "hastable" => {
                let name = name()?;
                self.0.with_schema(|schema| schema.has_table(&name)).into()
            }
            "gettable" => {
                let name = name()?;
                let found = self
                    .0
                    .with_schema(|schema| schema.get_table(&name).map(drop));
                found.map_err(|error| from_dbal(&error))?;
                self.table(name)
            }
            "gettables" => {
                let names = self.0.with_schema(|schema| {
                    let tables = schema.get_tables().into_iter();
                    tables.map(|table| table.get_name()).collect::<Vec<_>>()
                });
                PhpArray::list(names.into_iter().map(|name| self.table(name))).into()
            }
            "createtable" => {
                let name = name()?;
                let made = self
                    .0
                    .with_schema(|schema| schema.create_table(&name).map(drop));
                made.map_err(|error| from_dbal(&error))?;
                self.table(name)
            }
            "droptable" => {
                let name = name()?;
                let dropped = self
                    .0
                    .with_schema(|schema| schema.drop_table(&name).map(drop));
                dropped.map_err(|error| from_dbal(&error))?;
                Value::new_object(Self(self.0.clone()))
            }
            _ => return Ok(None),
        }))
    }
}

impl PhpObject for SchemaObject {
    fn class(&self) -> &'static str {
        "Doctrine\\DBAL\\Schema\\Schema"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}

struct TableObject {
    event: EventObject,
    /// `None` for the table of the class.
    name: Option<String>,
}

impl fmt::Debug for TableObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.class())
    }
}

impl TableObject {
    /// Uses the table, as long as the schema has it.
    fn with<R>(&self, change: impl FnOnce(&mut Table) -> R) -> Option<R> {
        match (&self.event, &self.name) {
            (EventObject::Table(event), None) => event.with_class_table(change),
            (event, name) => event.with_schema(|schema| {
                let table = schema.get_table_mut(name.as_deref()?).ok()?;
                Some(change(table))
            }),
        }
    }

    /// Changes the table, and gives `$this`.
    fn change(
        &self,
        change: impl FnOnce(&mut Table) -> Result<(), Exception>,
    ) -> Outcome<Option<Value>> {
        self.with(change)
            .unwrap_or(Ok(()))
            .map_err(|error| from_dbal(&error))?;
        Ok(Some(Value::new_object(Self {
            event: self.event.clone(),
            name: self.name.clone(),
        })))
    }

    fn call(&self, method: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let names = |index| texts(&php::values(&array(arguments, index).into())?);
        let ask = |question: &dyn Fn(&Table, &str) -> bool| {
            let name = text(arguments, 0)?;
            let answer = self.with(|table| question(table, &name)).unwrap_or(false);
            Ok(Some(answer.into()))
        };
        match method {
            "getname" => Ok(Some(
                self.with(|table| table.get_name())
                    .unwrap_or_default()
                    .into(),
            )),
            "hascolumn" => ask(&|table, name| table.has_column(name)),
            "hasindex" => ask(&|table, name| table.has_index(name)),
            "hasforeignkey" => ask(&|table, name| table.has_foreign_key(name)),
            "hasoption" => ask(&|table, name| table.has_option(name)),
            "getoption" => {
                let name = text(arguments, 0)?;
                Ok(self.with(|table| table.get_option(&name)))
            }
            "addoption" => {
                let (name, option) = (text(arguments, 0)?, value(arguments, 1));
                self.change(|table| {
                    table.add_option(&name, option);
                    Ok(())
                })
            }
            "addcolumn" => {
                let (name, kind) = (text(arguments, 0)?, text(arguments, 1)?);
                let options = array(arguments, 2);
                self.change(|table| table.add_column(&name, &kind, &options).map(drop))
            }
            "dropcolumn" => {
                let name = text(arguments, 0)?;
                self.change(|table| {
                    table.drop_column(&name);
                    Ok(())
                })
            }
            "addindex" => {
                let (columns, name) = (names(0)?, optional_text(arguments, 1)?);
                let (flags, options) = (names(2)?, array(arguments, 3));
                self.change(|table| {
                    let name = name.as_deref();
                    table.add_index(columns, name, flags, options).map(drop)
                })
            }
            "adduniqueindex" => {
                let (columns, name) = (names(0)?, optional_text(arguments, 1)?);
                let options = array(arguments, 2);
                self.change(|table| {
                    let name = name.as_deref();
                    table.add_unique_index(columns, name, options).map(drop)
                })
            }
            "dropindex" => {
                let name = text(arguments, 0)?;
                self.change(|table| table.drop_index(&name))
            }
            "addforeignkeyconstraint" => {
                let (foreign_table, name) = (text(arguments, 0)?, optional_text(arguments, 4)?);
                let (local, foreign) = (names(1)?, names(2)?);
                let options = array(arguments, 3);
                self.change(|table| {
                    let local: Vec<&str> = local.iter().map(String::as_str).collect();
                    let foreign: Vec<&str> = foreign.iter().map(String::as_str).collect();
                    table
                        .add_foreign_key_constraint(
                            &foreign_table,
                            &local,
                            &foreign,
                            options,
                            name.as_deref(),
                        )
                        .map(drop)
                })
            }
            _ => Ok(None),
        }
    }
}

impl PhpObject for TableObject {
    fn class(&self) -> &'static str {
        "Doctrine\\DBAL\\Schema\\Table"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}
