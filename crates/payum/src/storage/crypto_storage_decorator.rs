//! `CryptoStorageDecorator`.
//!
//! Upstream: payum/core/Payum/Core/Storage/CryptoStorageDecorator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Storage\CryptoStorageDecorator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Storage\StorageInterface"])
        .import(&[r"Payum\Core\Security\CypherInterface"])
        .property("private $decoratedStorage")
        .property("private $crypto")
        .method(
            "__construct(StorageInterface $decoratedStorage, CypherInterface $crypto)",
            constructor,
        )
        .method("create()", create)
        .method("support($model)", support)
        .method("update($model)", update)
        .method("delete($model)", delete)
        .method("find($id)", find)
        .method("findBy(array $criteria)", find_by)
        .method("identify($model)", identify)
        .method("private assertCrypted($model)", assert_crypted)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let decorated_storage = &args[0];
    let crypto = &args[1];
    this.set("decoratedStorage", decorated_storage.clone())?;
    this.set("crypto", crypto.clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, _: &[Value]) -> Outcome {
    let model = this.get("decoratedStorage")?.call("create", &[])?;
    this.call("assertCrypted", &[&model])?;
    Ok(model)
}

/// `support()`.
fn support(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.get("decoratedStorage")?.call("support", &[model])
}

/// `update()`.
fn update(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.call("assertCrypted", &[model])?;
    model.call("encrypt", &[&this.get("crypto")?])?;
    this.get("decoratedStorage")?.call("update", &[model])?;
    Ok(Value::Null)
}

/// `delete()`.
fn delete(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.get("decoratedStorage")?.call("delete", &[model])?;
    Ok(Value::Null)
}

/// `find()`.
fn find(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let model = this.get("decoratedStorage")?.call("find", &[id])?;
    this.call("assertCrypted", &[&model])?;
    model.call("decrypt", &[&this.get("crypto")?])?;
    Ok(model)
}

/// `findBy()`.
fn find_by(this: &Value, args: &[Value]) -> Outcome {
    let criteria = &args[0];
    let models = this.get("decoratedStorage")?.call("findBy", &[criteria])?;
    for (_, model) in models.pairs()? {
        this.call("assertCrypted", &[&model])?;
        model.call("decrypt", &[&this.get("crypto")?])?;
    }
    Ok(models)
}

/// `identify()`.
fn identify(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    this.get("decoratedStorage")?.call("identify", &[model])
}

/// `assertCrypted()`.
fn assert_crypted(_: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    if loose(
        &Value::from(false),
        &Value::from(model.is_a(r"Payum\Core\Security\CryptedInterface")),
    ) {
        return Err(php::exception(
            "LogicException",
            &[&php::sprintf(&[
                &Value::from(
                    "The model %s must implement %s interface. It is required for this decorator.",
                ),
                &php::get_class(&[model])?,
                &Value::from(r"Payum\Core\Security\CryptedInterface"),
            ])?],
        )?);
    }
    Ok(Value::Null)
}
