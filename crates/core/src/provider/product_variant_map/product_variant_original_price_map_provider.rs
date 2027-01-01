//! `ProductVariantOriginalPriceMapProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Provider/ProductVariantMap/ProductVariantOriginalPriceMapProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Provider\ProductVariantMap\ProductVariantOriginalPriceMapProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Core\Provider\ProductVariantMap\ProductVariantMapProviderInterface"])
.import(&[r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface", r"Sylius\Component\Core\Calculator\ProductVariantPricesCalculatorInterface", r"Sylius\Component\Core\Model\ProductVariantInterface"])
.property("private CatalogPricesCalculatorInterface|ProductVariantPricesCalculatorInterface $calculator")
.method("__construct(\
                 CatalogPricesCalculatorInterface|ProductVariantPricesCalculatorInterface \
                 $calculator)", constructor)
.method("provide(ProductVariantInterface $variant, array $context): array", provide)
.method("supports(ProductVariantInterface $variant, array $context): bool", supports)
.method("private isPriceLowerThanOriginalPrice(\
                 ProductVariantInterface $variant, array $context): bool", is_price_lower_than_original_price)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("calculator", args[0].clone())?;
    if !this
        .get("calculator")?
        .is_a(r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface")
    {
        php::trigger_deprecation(&[
            &Value::from("sylius/sylius"),
            &Value::from("2.3"),
            &Value::from(
                "Passing an instance of \"%s\" as $calculator is deprecated. It will require \
                 \"%s\" since Sylius 3.0.",
            ),
            &Value::from(
                r"Sylius\Component\Core\Calculator\ProductVariantPricesCalculatorInterface",
            ),
            &Value::from(r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface"),
        ])?;
    }
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let context = &args[1];
    Ok(Value::from(
        php_array!["original-price" => this.get("calculator")?.call("calculateOriginal", &[variant, context])?],
    ))
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let context = &args[1];
    Ok(Value::from(
        context.has_item(&Value::from("channel"))?
            && context
                .item(&Value::from("channel"))?
                .is_a(r"Sylius\Component\Core\Model\ChannelInterface")
            && !variant
                .call(
                    "getChannelPricingForChannel",
                    &[&context.item(&Value::from("channel"))?],
                )?
                .is_null()
            && this
                .call("isPriceLowerThanOriginalPrice", &[variant, context])?
                .is_truthy(),
    ))
}

/// `isPriceLowerThanOriginalPrice()`.
fn is_price_lower_than_original_price(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let context = &args[1];
    Ok(Value::from(ops::less(
        &this
            .get("calculator")?
            .call("calculate", &[variant, context])?,
        &this
            .get("calculator")?
            .call("calculateOriginal", &[variant, context])?,
    )))
}
