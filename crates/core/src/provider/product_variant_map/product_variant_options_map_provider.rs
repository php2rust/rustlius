//! `ProductVariantOptionsMapProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Provider/ProductVariantMap/ProductVariantOptionsMapProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Provider\ProductVariantMap\ProductVariantOptionsMapProvider";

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
    let mut data = Value::from(PhpArray::new());
    for (_, option_value) in variant.call("getOptionValues", &[])?.pairs()? {
        php::assign(
            &mut data,
            &[Some(option_value.call("getOptionCode", &[])?)],
            option_value.call("getCode", &[])?,
        )?;
    }
    Ok(data)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    Ok(Value::from(
        !variant
            .call("getOptionValues", &[])?
            .call("isEmpty", &[])?
            .is_truthy(),
    ))
}
