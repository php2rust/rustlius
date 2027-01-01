//! `CustomerShowMenuBuilderEvent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Event/CustomerShowMenuBuilderEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Event\CustomerShowMenuBuilderEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent")
        .import(&[
            r"Knp\Menu\FactoryInterface",
            r"Knp\Menu\ItemInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
        ])
        .property("private CustomerInterface $customer")
        .method(
            "__construct(\
                 FactoryInterface $factory, ItemInterface $menu, CustomerInterface $customer)",
            constructor,
        )
        .getter("getCustomer(): CustomerInterface", "customer")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customer", args[2].clone())?;
    let factory = &args[0];
    let menu = &args[1];
    this.call_of(
        r"Sylius\Bundle\UiBundle\Menu\Event\MenuBuilderEvent",
        "__construct",
        &[factory, menu],
    )?;
    Ok(Value::Null)
}
