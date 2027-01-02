//! `DoctrineStorage`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Doctrine/Storage/DoctrineStorage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Doctrine\Storage\DoctrineStorage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Storage\AbstractStorage")
        .import(&[r"Doctrine\Persistence\ObjectManager"])
        .property("protected $objectManager")
        .method(
            "__construct(ObjectManager $objectManager, $modelClass)",
            constructor,
        )
        .method("findBy(array $criteria)", find_by)
        .method("protected doFind($id)", do_find)
        .method("protected doUpdateModel($model)", do_update_model)
        .method("protected doDeleteModel($model)", do_delete_model)
        .method("protected doGetIdentity($model)", do_get_identity)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let object_manager = &args[0];
    let model_class = &args[1];
    this.call_of(
        r"Payum\Core\Storage\AbstractStorage",
        "__construct",
        &[model_class],
    )?;
    this.set("objectManager", object_manager.clone())?;
    Ok(Value::Null)
}

/// `findBy()`.
fn find_by(this: &Value, args: &[Value]) -> Outcome {
    let criteria = &args[0];
    this.get("objectManager")?
        .call("getRepository", &[&this.get("modelClass")?])?
        .call("findBy", &[criteria])
}

/// `doFind()`.
fn do_find(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    this.get("objectManager")?
        .call("find", &[&this.get("modelClass")?, id])
}

/// `doUpdateModel()`.
fn do_update_model(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.get("objectManager")?.call("persist", &[model])?;
    this.get("objectManager")?.call("flush", &[])?;
    Ok(Value::Null)
}

/// `doDeleteModel()`.
fn do_delete_model(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.get("objectManager")?.call("remove", &[model])?;
    this.get("objectManager")?.call("flush", &[])?;
    Ok(Value::Null)
}

/// `doGetIdentity()`.
fn do_get_identity(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    let model_metadata = this
        .get("objectManager")?
        .call("getClassMetadata", &[&php::get_class(&[model])?])?;
    let mut id = model_metadata.call("getIdentifierValues", &[model])?;
    if ops::less(&Value::from(1), &php::count(&[&id])?) {
        return Err(php::exception(
            "LogicException",
            &[&Value::from("Storage not support composite primary ids")],
        )?);
    }
    construct(
        r"Payum\Core\Model\Identity",
        &[&php::array_shift(&mut id, &[])?, model],
    )
}
