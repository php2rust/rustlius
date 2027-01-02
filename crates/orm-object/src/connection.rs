//! The connection of an entity manager.
//!
//! Upstream: doctrine/dbal src/Connection.php

use std::fmt;
use std::sync::Arc;

use doctrine_bundle::services::query_builder::{ConnectionHolder, SharedConnection, call_shared};
use php_class::{Outcome, Php as _};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use php2rs_doctrine_dbal::Connection;
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::exception::from_dbal;
use php2rs_doctrine_orm::run_now::run_now;

use crate::platform;

const CLASS: &str = "Doctrine\\DBAL\\Connection";

struct ConnectionObject(Arc<dyn EntityManagerInterface>);

impl ConnectionHolder for ConnectionObject {
    fn connection(&self) -> &Connection {
        self.0.get_connection()
    }
}

impl fmt::Debug for ConnectionObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(CLASS)
    }
}

pub(crate) fn object_of(manager: Arc<dyn EntityManagerInterface>) -> Value {
    Value::new_object(ConnectionObject(manager))
}

impl PhpObject for ConnectionObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        if name.eq_ignore_ascii_case("getDatabasePlatform") {
            return Some(run_now(async {
                let platform = self
                    .0
                    .get_connection()
                    .get_database_platform()
                    .await
                    .map_err(|error| from_dbal(&error))?;
                Ok(platform::object_of(platform.class()))
            }));
        }
        let shared: SharedConnection = Arc::new(Self(Arc::clone(&self.0)));
        let this = object_of(Arc::clone(&self.0));
        call_shared(&shared, &this, name, arguments)
    }
}

/// `(string) $value` of each value.
pub(crate) fn texts(values: &[Value]) -> Outcome<Vec<String>> {
    values.iter().map(Value::text).collect()
}
