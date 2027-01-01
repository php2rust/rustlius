//! `ProductVariantLivePropTrait`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product/Trait/ProductVariantLivePropTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn product_variant_live_prop(class: Class) -> Class {
    class
.property(r"?\Sylius\Component\Core\Model\ProductVariantInterface $variant = null")
.property(r"protected \Sylius\Component\Core\Repository\ProductVariantRepositoryInterface $productVariantRepository")
.method("hydrateProductVariant(\
                 mixed $value): ?\\Sylius\\Component\\Core\\Model\\ProductVariantInterface", hydrate_product_variant)
.method("dehydrateProductVariant(\
                 ?\\Sylius\\Component\\Core\\Model\\ProductVariantInterface $product): mixed", dehydrate_product_variant)
.setter("protected initializeProductVariant(\
                 \\Sylius\\Component\\Core\\Repository\\ProductVariantRepositoryInterface \
                 $productVariantRepository): void", "productVariantRepository")
.attribute("$variant", "LiveProp", &[("hydrateWith", "hydrateProductVariant".into()), ("dehydrateWith", "dehydrateProductVariant".into())])
}

/// `hydrateProductVariant()`.
fn hydrate_product_variant(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !value.is_truthy() {
        return Ok(Value::Null);
    }
    let variant = this
        .get("productVariantRepository")?
        .call("find", &[value])?;
    Ok(variant)
}

/// `dehydrateProductVariant()`.
fn dehydrate_product_variant(_: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    Ok(match product.clone() {
        Value::Null => Value::Null,
        object => object.call("getId", &[])?,
    })
}
