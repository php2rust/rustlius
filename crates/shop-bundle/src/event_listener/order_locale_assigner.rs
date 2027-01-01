//! `OrderLocaleAssigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/OrderLocaleAssigner.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\OrderLocaleAssigner";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        ])
        .property("private LocaleContextInterface $localeContext")
        .method(
            "__construct(LocaleContextInterface $localeContext)",
            constructor,
        )
        .method("assignLocale(GenericEvent $event): void", assign_locale)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeContext", args[0].clone())?;
    Ok(Value::Null)
}

/// `assignLocale()`.
fn assign_locale(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let order = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    order.call(
        "setLocaleCode",
        &[&this.get("localeContext")?.call("getLocaleCode", &[])?],
    )?;
    Ok(Value::Null)
}
