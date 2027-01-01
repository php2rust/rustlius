//! `ProductVariantsMapProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Provider/ProductVariantMap/ProductVariantsMapProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Provider\ProductVariantMap\ProductVariantsMapProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Provider\ProductVariantMap\ProductVariantsMapProviderInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Core\Model\ProductVariantInterface",
        ])
        .property("private iterable $dataMapProviders")
        .method("__construct(iterable $dataMapProviders)", constructor)
        .method(
            "provide(ProductInterface $product, array $context): array",
            provide,
        )
        .method(
            "private getMapForVariant(ProductVariantInterface $variant, array $context): array",
            get_map_for_variant,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("dataMapProviders", args[0].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let context = &args[1];
    let mut variants_map = Value::from(PhpArray::new());
    for (_, variant) in product.call("getEnabledVariants", &[])?.pairs()? {
        php::assign(
            &mut variants_map,
            &[None],
            this.call("getMapForVariant", &[&variant, context])?,
        )?;
    }
    Ok(variants_map)
}

/// `getMapForVariant()`.
fn get_map_for_variant(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let context = &args[1];
    let mut data = Value::from(PhpArray::new());
    for (_, data_map_provider) in this.get("dataMapProviders")?.pairs()? {
        if data_map_provider
            .call("supports", &[variant, context])?
            .is_truthy()
        {
            data = ops::add(
                &data,
                &data_map_provider.call("provide", &[variant, context])?,
            )?;
        }
    }
    Ok(data)
}
