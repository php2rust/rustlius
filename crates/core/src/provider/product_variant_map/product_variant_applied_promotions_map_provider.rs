//! `ProductVariantAppliedPromotionsMapProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Provider/ProductVariantMap/ProductVariantAppliedPromotionsMapProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Provider\ProductVariantMap\ProductVariantAppliedPromotionsMapProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Provider\ProductVariantMap\ProductVariantMapProviderInterface",
        ])
        .import(&[r"Sylius\Component\Core\Model\ProductVariantInterface"])
        .method(
            "provide(ProductVariantInterface $variant, array $context): array",
            provide,
        )
        .method(
            "supports(ProductVariantInterface $variant, array $context): bool",
            supports,
        )
        .register();
}

/// `provide()`.
fn provide(_: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let context = &args[1];
    Ok(Value::from(
        php_array!["applied_promotions" => variant.call("getAppliedPromotionsForChannel", &[&context.item(&Value::from("channel"))?])?.call("toArray", &[])?],
    ))
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let context = &args[1];
    Ok(Value::from(
        context.has_item(&Value::from("channel"))?
            && context
                .item(&Value::from("channel"))?
                .is_a(r"Sylius\Component\Core\Model\ChannelInterface")
            && !variant
                .call(
                    "getAppliedPromotionsForChannel",
                    &[&context.item(&Value::from("channel"))?],
                )?
                .call("isEmpty", &[])?
                .is_truthy(),
    ))
}
