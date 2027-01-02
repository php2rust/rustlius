//! `AbstractStorage`.
//!
//! Upstream: payum/core/Payum/Core/Storage/AbstractStorage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Storage\AbstractStorage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Payum\Core\Storage\StorageInterface"])
        .property("protected $modelClass")
        .setter("__construct($modelClass)", "modelClass")
        .method("create()", create)
        .method("support($model)", support)
        .method("update($model)", update)
        .method("find($id)", find)
        .method("delete($model)", delete)
        .method("identify($model)", identify)
        .method("protected doUpdateModel($model)", |_, _| {
            Err(php::abstract_method(
                r"Payum\Core\Storage\AbstractStorage",
                "doUpdateModel",
            ))
        })
        .method("protected doDeleteModel($model)", |_, _| {
            Err(php::abstract_method(
                r"Payum\Core\Storage\AbstractStorage",
                "doDeleteModel",
            ))
        })
        .method("protected doGetIdentity($model)", |_, _| {
            Err(php::abstract_method(
                r"Payum\Core\Storage\AbstractStorage",
                "doGetIdentity",
            ))
        })
        .method("protected doFind($id)", |_, _| {
            Err(php::abstract_method(
                r"Payum\Core\Storage\AbstractStorage",
                "doFind",
            ))
        })
        .method(
            "protected assertModelSupported($model)",
            assert_model_supported,
        )
        .register();
}

/// `create()`.
fn create(this: &Value, _: &[Value]) -> Outcome {
    construct(&this.get("modelClass")?.text()?, &[])
}

/// `support()`.
fn support(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    Ok(Value::from(model.is_a(&this.get("modelClass")?.text()?)))
}

/// `update()`.
fn update(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.call("assertModelSupported", &[model])?;
    this.call("doUpdateModel", &[model])?;
    Ok(Value::Null)
}

/// `find()`.
fn find(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    if id.is_a(r"Payum\Core\Storage\IdentityInterface") {
        if same(
            &php::ltrim(&[&id.call("getClass", &[])?, &Value::from(r"\")])?,
            &php::ltrim(&[&this.get("modelClass")?, &Value::from(r"\")])?,
        ) {
            return this.call("doFind", &[&id.call("getId", &[])?]);
        }
        return Ok(Value::Null);
    }
    this.call("doFind", &[id])
}

/// `delete()`.
fn delete(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.call("assertModelSupported", &[model])?;
    this.call("doDeleteModel", &[model])?;
    Ok(Value::Null)
}

/// `identify()`.
fn identify(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.call("assertModelSupported", &[model])?;
    this.call("doGetIdentity", &[model])
}

/// `assertModelSupported()`.
fn assert_model_supported(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    if loose(&Value::from(false), &this.call("support", &[model])?) {
        return Err(php::exception(
            r"Payum\Core\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Invalid model given. Should be instance of %s but it is %s"),
                &this.get("modelClass")?,
                &if php::is_object(&[model])?.is_truthy() {
                    php::get_class(&[model])?
                } else {
                    php::gettype(&[model])?
                },
            ])?],
        )?);
    }
    Ok(Value::Null)
}
