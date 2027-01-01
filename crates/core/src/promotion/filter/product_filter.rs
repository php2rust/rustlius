//! `ProductFilter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Filter/ProductFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Filter\ProductFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Promotion\Filter\FilterInterface"])
        .method("filter(array $items, array $configuration): array", filter)
        .register();
}

/// `filter()`.
fn filter(_: &Value, args: &[Value]) -> Outcome {
    let items = &args[0];
    let configuration = &args[1];
    if !configuration
        .item(&Value::from("filters"))?
        .item(&Value::from("products_filter"))?
        .item(&Value::from("products"))?
        .is_truthy()
    {
        return Ok(items.clone());
    }
    let mut filtered_items = Value::from(PhpArray::new());
    for (_, item) in items.pairs()? {
        if php::in_array(&[
            &item.call("getProduct", &[])?.call("getCode", &[])?,
            &configuration
                .item(&Value::from("filters"))?
                .item(&Value::from("products_filter"))?
                .item(&Value::from("products"))?,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            php::assign(&mut filtered_items, &[None], item.clone())?;
        }
    }
    Ok(filtered_items)
}
