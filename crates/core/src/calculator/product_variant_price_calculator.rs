//! `ProductVariantPriceCalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Calculator/ProductVariantPriceCalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Calculator\ProductVariantPriceCalculator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface", r"Sylius\Component\Core\Calculator\ProductVariantPricesCalculatorInterface"])
.import(&[r"Sylius\Component\Core\Checker\ProductVariantLowestPriceDisplayCheckerInterface", r"Sylius\Component\Core\Model\ProductVariantInterface"])
.property("private ProductVariantLowestPriceDisplayCheckerInterface $productVariantLowestPriceDisplayChecker")
.method("__construct(\
                 ProductVariantLowestPriceDisplayCheckerInterface \
                 $productVariantLowestPriceDisplayChecker)", constructor)
.method("calculate(ProductVariantInterface $productVariant, array $context): int", calculate)
.method("calculateOriginal(ProductVariantInterface $productVariant, array $context): int", calculate_original)
.method("calculateLowestPriceBeforeDiscount(\
                 ProductVariantInterface $productVariant, array $context): ?int", calculate_lowest_price_before_discount)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantLowestPriceDisplayChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `calculate()`.
fn calculate(_: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    let context = &args[1];
    assert::key_exists(&[context, &Value::from("channel")])?;
    let channel_pricing = product_variant.call(
        "getChannelPricingForChannel",
        &[&context.item(&Value::from("channel"))?],
    )?;
    if channel_pricing.is_null() || channel_pricing.call("getPrice", &[])?.is_null() {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Core\Exception\MissingChannelConfigurationException",
            "createForProductVariantChannelPricing",
            &[product_variant, &context.item(&Value::from("channel"))?],
        )?));
    }
    channel_pricing.call("getPrice", &[])
}

/// `calculateOriginal()`.
fn calculate_original(_: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    let context = &args[1];
    assert::key_exists(&[context, &Value::from("channel")])?;
    let channel_pricing = product_variant.call(
        "getChannelPricingForChannel",
        &[&context.item(&Value::from("channel"))?],
    )?;
    if channel_pricing.is_null() {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Core\Exception\MissingChannelConfigurationException",
            "createForProductVariantChannelPricing",
            &[product_variant, &context.item(&Value::from("channel"))?],
        )?));
    }
    if !channel_pricing.call("getOriginalPrice", &[])?.is_null() {
        return channel_pricing.call("getOriginalPrice", &[]);
    }
    if !channel_pricing.call("getPrice", &[])?.is_null() {
        return channel_pricing.call("getPrice", &[]);
    }
    Err(php::to_thrown(&call_static(
        r"Sylius\Component\Core\Exception\MissingChannelConfigurationException",
        "createForProductVariantChannelPricing",
        &[product_variant, &context.item(&Value::from("channel"))?],
    )?))
}

/// `calculateLowestPriceBeforeDiscount()`.
fn calculate_lowest_price_before_discount(this: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    let context = &args[1];
    assert::key_exists(&[context, &Value::from("channel")])?;
    let channel = context.item(&Value::from("channel"))?;
    assert::is_instance_of(&[
        &channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    let channel_pricing = product_variant.call("getChannelPricingForChannel", &[&channel])?;
    if channel_pricing.is_null() {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Core\Exception\MissingChannelConfigurationException",
            "createForProductVariantChannelPricing",
            &[product_variant, &channel],
        )?));
    }
    if !this
        .get("productVariantLowestPriceDisplayChecker")?
        .call("isLowestPriceDisplayable", &[product_variant, context])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    channel_pricing.call("getLowestPriceBeforeDiscount", &[])
}
