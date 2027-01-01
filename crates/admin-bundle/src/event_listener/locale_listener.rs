//! `LocaleListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/EventListener/LocaleListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\EventListener\LocaleListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\LocaleBundle\Checker\LocaleUsageCheckerInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        ])
        .property("private LocaleUsageCheckerInterface $localeUsageChecker")
        .method(
            "__construct(LocaleUsageCheckerInterface $localeUsageChecker)",
            constructor,
        )
        .method("preDelete(GenericEvent $event): void", pre_delete)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeUsageChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `preDelete()`.
fn pre_delete(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let locale = event.call("getSubject", &[])?;
    if !this
        .get("localeUsageChecker")?
        .call("isUsed", &[&locale.call("getCode", &[])?])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    event.call(
        "stop",
        &[
            &Value::from("sylius.locale.delete.is_used"),
            &Value::from("error"),
            &Value::from(PhpArray::new()),
            &Value::from(422),
        ],
    )?;
    Ok(Value::Null)
}
