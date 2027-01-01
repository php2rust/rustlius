//! `OrderItemNamesSetter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Order/OrderItemNamesSetter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Order\OrderItemNamesSetter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Order\OrderItemNamesSetterInterface"])
        .import(&[r"Sylius\Component\Core\Model\OrderInterface"])
        .method("__invoke(OrderInterface $order): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let locale_code = order.call("getLocaleCode", &[])?;
    for (_, item) in order.call("getItems", &[])?.pairs()? {
        let variant = item.call("getVariant", &[])?;
        if !variant.is_null() {
            item.call(
                "setVariantName",
                &[&variant
                    .call("getTranslation", &[&locale_code])?
                    .call("getName", &[])?],
            )?;
        }
        if !variant.is_null() && !variant.call("getProduct", &[])?.is_null() {
            item.call(
                "setProductName",
                &[&variant
                    .call("getProduct", &[])?
                    .call("getTranslation", &[&locale_code])?
                    .call("getName", &[])?],
            )?;
        }
    }
    Ok(Value::Null)
}
