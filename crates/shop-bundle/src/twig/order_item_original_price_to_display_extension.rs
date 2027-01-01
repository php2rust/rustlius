//! `OrderItemOriginalPriceToDisplayExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/OrderItemOriginalPriceToDisplayExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\OrderItemOriginalPriceToDisplayExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Core\Model\OrderItem"])
        .method("getFunctions(): array", get_functions)
        .method(
            "getOriginalPriceToDisplay(OrderItem $item): ?int",
            get_original_price_to_display,
        )
        .register();
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_order_item_original_price_to_display"),
            &Value::from(php_array![this.clone(), "getOriginalPriceToDisplay"])
        ]
    )?]))
}

/// `getOriginalPriceToDisplay()`.
fn get_original_price_to_display(_: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let unit_price = item.call("getUnitPrice", &[])?;
    let original_unit_price = item.call("getOriginalUnitPrice", &[])?;
    let discounted_unit_price = item.call("getDiscountedUnitPrice", &[])?;
    if !original_unit_price.is_null()
        && (ops::less(&unit_price, &original_unit_price)
            || ops::less(&discounted_unit_price, &original_unit_price))
    {
        return Ok(original_unit_price);
    }
    if original_unit_price.is_null() && ops::less(&discounted_unit_price, &unit_price) {
        return Ok(unit_price);
    }
    Ok(Value::Null)
}
