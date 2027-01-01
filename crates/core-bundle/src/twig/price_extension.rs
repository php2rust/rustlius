//! `PriceExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Twig/PriceExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Twig\PriceExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Twig\Extension\AbstractExtension")
.import(&[r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface", r"Sylius\Component\Core\Calculator\ProductVariantPricesCalculatorInterface", r"Sylius\Component\Core\Model\ProductVariantInterface"])
.property("private readonly CatalogPricesCalculatorInterface|ProductVariantPricesCalculatorInterface $productVariantPricesCalculator")
.method("__construct(\
                 CatalogPricesCalculatorInterface|ProductVariantPricesCalculatorInterface \
                 $productVariantPricesCalculator)", constructor)
.method("getFilters(): array", get_filters)
.method("getPrice(ProductVariantInterface $productVariant, array $context): int", get_price)
.method("getOriginalPrice(ProductVariantInterface $productVariant, array $context): int", get_original_price)
.method("getLowestPriceBeforeDiscount(\
                 ProductVariantInterface $productVariant, array $context): ?int", get_lowest_price_before_discount)
.method("hasLowestPriceBeforeDiscount(\
                 ProductVariantInterface $productVariant, array $context): bool", has_lowest_price_before_discount)
.method("hasDiscount(ProductVariantInterface $productVariant, array $context): bool", has_discount)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantPricesCalculator", args[0].clone())?;
    if !this
        .get("productVariantPricesCalculator")?
        .is_a(r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface")
    {
        php::trigger_deprecation(&[
            &Value::from("sylius/sylius"),
            &Value::from("2.3"),
            &Value::from(
                "Passing an instance of \"%s\" as $productVariantPricesCalculator is \
                 deprecated. It will require \"%s\" since Sylius 3.0.",
            ),
            &Value::from(
                r"Sylius\Component\Core\Calculator\ProductVariantPricesCalculatorInterface",
            ),
            &Value::from(r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface"),
        ])?;
    }
    Ok(Value::Null)
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("sylius_calculate_price"),
                &Value::from(php_array![this.clone(), "getPrice"])
            ]
        )?,
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("sylius_calculate_original_price"),
                &Value::from(php_array![this.clone(), "getOriginalPrice"])
            ]
        )?,
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("sylius_has_discount"),
                &Value::from(php_array![this.clone(), "hasDiscount"])
            ]
        )?,
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("sylius_has_lowest_price"),
                &Value::from(php_array![this.clone(), "hasLowestPriceBeforeDiscount"])
            ]
        )?,
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("sylius_calculate_lowest_price"),
                &Value::from(php_array![this.clone(), "getLowestPriceBeforeDiscount"])
            ]
        )?
    ]))
}

/// `getPrice()`.
fn get_price(this: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    let context = &args[1];
    assert::key_exists(&[context, &Value::from("channel")])?;
    this.get("productVariantPricesCalculator")?
        .call("calculate", &[product_variant, context])
}

/// `getOriginalPrice()`.
fn get_original_price(this: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    let context = &args[1];
    assert::key_exists(&[context, &Value::from("channel")])?;
    this.get("productVariantPricesCalculator")?
        .call("calculateOriginal", &[product_variant, context])
}

/// `getLowestPriceBeforeDiscount()`.
fn get_lowest_price_before_discount(this: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    let context = &args[1];
    assert::key_exists(&[context, &Value::from("channel")])?;
    this.get("productVariantPricesCalculator")?.call(
        "calculateLowestPriceBeforeDiscount",
        &[product_variant, context],
    )
}

/// `hasLowestPriceBeforeDiscount()`.
fn has_lowest_price_before_discount(this: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    let context = &args[1];
    assert::key_exists(&[context, &Value::from("channel")])?;
    Ok(Value::from(
        !this
            .call("getLowestPriceBeforeDiscount", &[product_variant, context])?
            .is_null(),
    ))
}

/// `hasDiscount()`.
fn has_discount(this: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    let context = &args[1];
    assert::key_exists(&[context, &Value::from("channel")])?;
    Ok(Value::from(ops::less(
        &this.call("getPrice", &[product_variant, context])?,
        &this.call("getOriginalPrice", &[product_variant, context])?,
    )))
}
