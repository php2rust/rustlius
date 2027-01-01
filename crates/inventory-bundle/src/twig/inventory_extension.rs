//! `InventoryExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/InventoryBundle/Twig/InventoryExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\InventoryBundle\Twig\InventoryExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Inventory\Checker\AvailabilityCheckerInterface"])
        .property("private AvailabilityCheckerInterface $availabilityChecker")
        .method(
            "__construct(AvailabilityCheckerInterface $availabilityChecker)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("availabilityChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_inventory_is_available"),
                &Value::from(php_array![
                    this.get("availabilityChecker")?,
                    "isStockAvailable"
                ])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_inventory_is_sufficient"),
                &Value::from(php_array![
                    this.get("availabilityChecker")?,
                    "isStockSufficient"
                ])
            ]
        )?
    ]))
}
