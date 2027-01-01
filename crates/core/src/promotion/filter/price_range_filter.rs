//! `PriceRangeFilter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Filter/PriceRangeFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Filter\PriceRangeFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Promotion\Filter\FilterInterface"])
        .import(&[
            r"Sylius\Component\Core\Calculator\ProductVariantPricesCalculatorInterface",
            r"Sylius\Component\Core\Model\ProductVariantInterface",
        ])
        .property("private ProductVariantPricesCalculatorInterface $productVariantPricesCalculator")
        .method(
            "__construct(ProductVariantPricesCalculatorInterface $productVariantPricesCalculator)",
            constructor,
        )
        .method("filter(array $items, array $configuration): array", filter)
        .method(
            "private isItemVariantInPriceRange(\
                 ProductVariantInterface $variant, array $configuration): bool",
            is_item_variant_in_price_range,
        )
        .method(
            "private isConfigured(array $configuration): bool",
            is_configured,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantPricesCalculator", args[0].clone())?;
    Ok(Value::Null)
}

/// `filter()`.
fn filter(this: &Value, args: &[Value]) -> Outcome {
    let items = &args[0];
    let configuration = &args[1];
    if !this.call("isConfigured", &[configuration])?.is_truthy() {
        return Ok(items.clone());
    }
    assert::key_exists(&[configuration, &Value::from("channel")])?;
    let mut filtered_items = Value::from(PhpArray::new());
    for (_, item) in items.pairs()? {
        if this
            .call(
                "isItemVariantInPriceRange",
                &[&item.call("getVariant", &[])?, configuration],
            )?
            .is_truthy()
        {
            php::assign(&mut filtered_items, &[None], item.clone())?;
        }
    }
    Ok(filtered_items)
}

/// `isItemVariantInPriceRange()`.
fn is_item_variant_in_price_range(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let configuration = &args[1];
    let price = this.get("productVariantPricesCalculator")?.call(
        "calculate",
        &[
            variant,
            &Value::from(php_array!["channel" => configuration.item(&Value::from("channel"))?]),
        ],
    )?;
    let price_range = configuration
        .item(&Value::from("filters"))?
        .item(&Value::from("price_range_filter"))?;
    if price_range.has_item(&Value::from("min"))? && price_range.has_item(&Value::from("max"))? {
        return Ok(Value::from(
            !ops::less(&price, &price_range.item(&Value::from("min"))?)
                && !ops::less(&price_range.item(&Value::from("max"))?, &price),
        ));
    }
    Ok(Value::from(
        (!price_range.has_item(&Value::from("min"))?
            && !ops::less(&price_range.item(&Value::from("max"))?, &price))
            || (!price_range.has_item(&Value::from("max"))?
                && !ops::less(&price, &price_range.item(&Value::from("min"))?)),
    ))
}

/// `isConfigured()`.
fn is_configured(_: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    Ok(Value::from(
        configuration
            .item(&Value::from("filters"))?
            .item(&Value::from("price_range_filter"))?
            .has_item(&Value::from("min"))?
            || configuration
                .item(&Value::from("filters"))?
                .item(&Value::from("price_range_filter"))?
                .has_item(&Value::from("max"))?,
    ))
}
