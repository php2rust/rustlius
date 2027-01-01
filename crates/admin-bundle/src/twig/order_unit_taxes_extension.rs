//! `OrderUnitTaxesExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/OrderUnitTaxesExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\OrderUnitTaxesExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Core\Model\OrderItemInterface"])
        .method("getFunctions(): array", get_functions)
        .method(
            "getIncludedTax(OrderItemInterface $orderItemUnit): int",
            get_included_tax,
        )
        .method(
            "getExcludedTax(OrderItemInterface $orderItemUnit): int",
            get_excluded_tax,
        )
        .method(
            "private getAmount(OrderItemInterface $orderItem, bool $neutral): int",
            get_amount,
        )
        .register();
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_admin_order_unit_tax_included"),
                &Value::from(php_array![this.clone(), "getIncludedTax"])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_admin_order_unit_tax_excluded"),
                &Value::from(php_array![this.clone(), "getExcludedTax"])
            ]
        )?
    ]))
}

/// `getIncludedTax()`.
fn get_included_tax(this: &Value, args: &[Value]) -> Outcome {
    let order_item_unit = &args[0];
    this.call("getAmount", &[order_item_unit, &Value::from(true)])
}

/// `getExcludedTax()`.
fn get_excluded_tax(this: &Value, args: &[Value]) -> Outcome {
    let order_item_unit = &args[0];
    this.call("getAmount", &[order_item_unit, &Value::from(false)])
}

/// `getAmount()`.
fn get_amount(_: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    let neutral = &args[1];
    let total = php::array_reduce(&[
        &order_item
            .call("getAdjustmentsRecursively", &[&Value::from("tax")])?
            .call("toArray", &[])?,
        &{
            let neutral = neutral.clone();
            php::closure(move |args| {
                let total = &args[0];
                let adjustment = &args[1];
                Ok(if same(&neutral, &adjustment.call("isNeutral", &[])?) {
                    ops::add(total, &adjustment.call("getAmount", &[])?)?
                } else {
                    total.clone()
                })
            })
        },
        &Value::from(0),
    ])?;
    Ok(total)
}
