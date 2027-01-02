//! `FilesystemStorage`.
//!
//! Upstream: payum/core/Payum/Core/Storage/FilesystemStorage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Storage\FilesystemStorage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Storage\AbstractStorage")
        .property("protected $storageDir")
        .property("protected $idProperty")
        .property("protected $identityMap")
        .method(
            "__construct($storageDir, $modelClass, $idProperty = 'payum_id')",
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
    let storage_dir = &args[0];
    let model_class = &args[1];
    let id_property = &args[2];
    this.call_of(
        r"Payum\Core\Storage\AbstractStorage",
        "__construct",
        &[model_class],
    )?;
    this.set("storageDir", storage_dir.clone())?;
    this.set("idProperty", id_property.clone())?;
    Ok(Value::Null)
}

/// `findBy()`.
fn find_by(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        r"Payum\Core\Exception\LogicException",
        &[&Value::from("Method is not supported by the storage.")],
    )?)
}

/// `doFind()`.
fn do_find(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    if this.get("identityMap")?.has_item(id)? {
        return this.get("identityMap")?.item(id);
    }
    if php::file_exists(&[&php::concat(&[
        &this.get("storageDir")?,
        &Value::from("/payum-model-"),
        id,
    ])?])?
    .is_truthy()
    {
        return Ok({
            this.assign_item(
                "identityMap",
                &[Some(id.clone())],
                php::unserialize(&[&php::file_get_contents(&[&php::concat(&[
                    &this.get("storageDir")?,
                    &Value::from("/payum-model-"),
                    id,
                ])?])?])?,
            )?;
            this.get("identityMap")?.item(id)?
        });
    }
    Ok(Value::Null)
}

/// `doUpdateModel()`.
fn do_update_model(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    let ro = construct("ReflectionObject", &[model])?;
    if loose(
        &Value::from(false),
        &ro.call("hasProperty", &[&this.get("idProperty")?])?,
    ) {
        model.set(&this.get("idProperty")?.text()?, Value::Null)?;
    }
    let rp = construct("ReflectionProperty", &[model, &this.get("idProperty")?])?;
    rp.call("setAccessible", &[&Value::from(true)])?;
    let mut id = rp.call("getValue", &[model])?;
    if loose(&Value::from(false), &id) {
        rp.call(
            "setValue",
            &[model, &{
                id = php::uniqid(&[])?;
                id.clone()
            }],
        )?;
    }
    rp.call("setAccessible", &[&Value::from(false)])?;
    this.assign_item("identityMap", &[Some(id.clone())], model.clone())?;
    php::file_put_contents(&[
        &php::concat(&[&this.get("storageDir")?, &Value::from("/payum-model-"), &id])?,
        &php::serialize(&[model])?,
    ])?;
    Ok(Value::Null)
}

/// `doDeleteModel()`.
fn do_delete_model(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    let rp = construct("ReflectionProperty", &[model, &this.get("idProperty")?])?;
    rp.call("setAccessible", &[&Value::from(true)])?;
    let id = rp.call("getValue", &[model])?;
    if id.is_truthy() {
        php::unlink(&[&php::concat(&[
            &this.get("storageDir")?,
            &Value::from("/payum-model-"),
            &id,
        ])?])?;
        this.unset_item("identityMap", &id)?;
    }
    Ok(Value::Null)
}

/// `doGetIdentity()`.
fn do_get_identity(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    let rp = construct("ReflectionProperty", &[model, &this.get("idProperty")?])?;
    rp.call("setAccessible", &[&Value::from(true)])?;
    let id = rp.call("getValue", &[model])?;
    if loose(&Value::from(false), &id) {
        return Err(php::exception(
            r"Payum\Core\Exception\LogicException",
            &[&Value::from(
                "The model must be persisted before usage of this method",
            )],
        )?);
    }
    construct(r"Payum\Core\Model\Identity", &[&id, model])
}
