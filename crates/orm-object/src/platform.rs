//! The platform of a connection.
//!
//! Upstream: doctrine/dbal src/Platforms/AbstractPlatform.php

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};

const NAMESPACE: &str = "Doctrine\\DBAL\\Platforms\\";

/// The platforms whose subclasses are for one version of a database: the
/// start of the names, and the parents.
const PARENTS: [(&str, &[&str]); 3] = [
    ("MySQL", &["AbstractMySQLPlatform", "MySQLPlatform"]),
    ("MariaDB", &["AbstractMySQLPlatform", "MariaDBPlatform"]),
    ("PostgreSQL", &["PostgreSQLPlatform"]),
];

/// The class of the platform; code asks what it is `instanceof`.
#[derive(Debug)]
struct PlatformObject(String);

pub(crate) fn object_of(class: &str) -> Value {
    Value::new_object(PlatformObject(class.to_owned()))
}

impl PhpObject for PlatformObject {
    fn class(&self) -> &str {
        &self.0
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        let Some(class) = class.strip_prefix(NAMESPACE) else {
            return false;
        };
        let name = self.0.strip_prefix(NAMESPACE).unwrap_or(&self.0);
        class == "AbstractPlatform"
            || PARENTS
                .iter()
                .any(|(start, parents)| name.starts_with(start) && parents.contains(&class))
    }
}
