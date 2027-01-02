//! `DoctrineStorage`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Storage/DoctrineStorage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Storage\DoctrineStorage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Bridge\Doctrine\Storage\DoctrineStorage")
        .method("protected doFind($id): ?object", do_find)
        .method("findBy(array $criteria): array", find_by)
        .register();
}

/// `doFind()`.
fn do_find(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let resource = this.call_of(
        r"Payum\Core\Bridge\Doctrine\Storage\DoctrineStorage",
        "doFind",
        &[id],
    )?;
    if resource.is_null() {
        return Ok(Value::Null);
    }
    if !resource.is_a(r"Sylius\Bundle\PayumBundle\Model\GatewayConfigInterface") {
        return Ok(resource);
    }
    Ok(if resource.call("getUsePayum", &[])?.is_truthy() {
        resource.clone()
    } else {
        Value::Null
    })
}

/// `findBy()`.
fn find_by(this: &Value, args: &[Value]) -> Outcome {
    let criteria = &args[0];
    let resources = this.call_of(
        r"Payum\Core\Bridge\Doctrine\Storage\DoctrineStorage",
        "findBy",
        &[criteria],
    )?;
    php::array_filter(&[
        &resources,
        &php::closure(move |args| {
            let resource = &args[0];
            if !resource.is_a(r"Sylius\Bundle\PayumBundle\Model\GatewayConfigInterface") {
                return Ok(Value::from(true));
            }
            resource.call("getUsePayum", &[])
        }),
    ])
}
