//! The connection of an entity manager.
//!
//! Upstream: doctrine/dbal src/Connection.php

use std::fmt;
use std::sync::Arc;

use php_class::{Outcome, Php as _};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use php2rs_doctrine_dbal::{Connection, Exception, ParameterTypes};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::exception::from_dbal;
use php2rs_doctrine_orm::run_now::run_now;

use crate::arguments::{array, parameter_type, text};

const CLASS: &str = "Doctrine\\DBAL\\Connection";

struct ConnectionObject(Arc<dyn EntityManagerInterface>);

impl fmt::Debug for ConnectionObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(CLASS)
    }
}

pub(crate) fn object_of(manager: Arc<dyn EntityManagerInterface>) -> Value {
    Value::new_object(ConnectionObject(manager))
}

/// The answer of the database now.
fn answer<T>(query: impl Future<Output = Result<T, Exception>>) -> Outcome<T> {
    run_now(async { query.await.map_err(|error| from_dbal(&error)) })
}

fn types(arguments: &[Value]) -> Outcome<ParameterTypes> {
    let mut types = ParameterTypes::new();
    for (key, kind) in array(arguments, 2).iter() {
        if let Some(kind) = parameter_type(kind)? {
            types.insert(key.clone(), kind);
        }
    }
    Ok(types)
}

fn call(connection: &Connection, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
    let parameters = array(arguments, 1);
    Ok(Some(match name {
        "executestatement" => {
            let (sql, types) = (text(arguments, 0)?, types(arguments)?);
            answer(connection.execute_statement(&sql, &parameters, &types))?.into()
        }
        "fetchallassociative" => {
            let (sql, types) = (text(arguments, 0)?, types(arguments)?);
            let rows = answer(connection.fetch_all_associative(&sql, &parameters, &types))?;
            PhpArray::list(rows.into_iter().map(Value::from)).into()
        }
        "fetchfirstcolumn" => {
            let (sql, types) = (text(arguments, 0)?, types(arguments)?);
            let values = answer(connection.fetch_first_column(&sql, &parameters, &types))?;
            PhpArray::list(values).into()
        }
        "begintransaction" => {
            answer(connection.begin_transaction())?;
            Value::Null
        }
        "commit" => {
            answer(connection.commit())?;
            Value::Null
        }
        "rollback" => {
            answer(connection.roll_back())?;
            Value::Null
        }
        _ => return Ok(None),
    }))
}

impl PhpObject for ConnectionObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        let name = name.to_ascii_lowercase();
        call(self.0.get_connection(), &name, arguments).transpose()
    }
}

/// `(string) $value` of each value.
pub(crate) fn texts(values: &[Value]) -> Outcome<Vec<String>> {
    values.iter().map(Value::text).collect()
}
