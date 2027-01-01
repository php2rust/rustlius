//! `AbstractLogEntry`.
//!
//! Upstream: gedmo/doctrine-extensions/src/Loggable/Entity/MappedSuperclass/AbstractLogEntry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Gedmo\Loggable\Entity\MappedSuperclass\AbstractLogEntry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Gedmo\Loggable\LogEntryInterface"])
        .property("protected $id")
        .property("protected $action")
        .property("protected $loggedAt")
        .property("protected $objectId")
        .property("protected $objectClass")
        .property("protected $version")
        .property("protected $data")
        .property("protected $username")
        .getter("getId()", "id")
        .getter("getAction()", "action")
        .setter("setAction($action)", "action")
        .getter("getObjectClass()", "objectClass")
        .setter("setObjectClass($objectClass)", "objectClass")
        .getter("getObjectId()", "objectId")
        .setter("setObjectId($objectId)", "objectId")
        .getter("getUsername()", "username")
        .setter("setUsername($username)", "username")
        .getter("getLoggedAt()", "loggedAt")
        .method("setLoggedAt()", set_logged_at)
        .getter("getData()", "data")
        .setter("setData($data)", "data")
        .setter("setVersion($version)", "version")
        .getter("getVersion()", "version")
        .register();
}

/// `setLoggedAt()`.
fn set_logged_at(this: &Value, _: &[Value]) -> Outcome {
    this.set("loggedAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}
