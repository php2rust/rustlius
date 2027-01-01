//! `ProductLivePropTrait`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product/Trait/ProductLivePropTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn product_live_prop(class: Class) -> Class {
    class
.property(r"?\Sylius\Component\Core\Model\ProductInterface $product = null")
.property(r"protected \Sylius\Component\Core\Repository\ProductRepositoryInterface $productRepository")
.method(r"hydrateProduct(mixed $value): ?\Sylius\Component\Core\Model\ProductInterface", hydrate_product)
.method(r"dehydrateProduct(?\Sylius\Component\Core\Model\ProductInterface $product): mixed", dehydrate_product)
.setter("protected initializeProduct(\
                 \\Sylius\\Resource\\Doctrine\\Persistence\\RepositoryInterface \
                 $productRepository): void", "productRepository")
.attribute("$product", "LiveProp", &[("hydrateWith", "hydrateProduct".into()), ("dehydrateWith", "dehydrateProduct".into())])
}

/// `hydrateProduct()`.
fn hydrate_product(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let product = this.get("productRepository")?.call("find", &[value])?;
    Ok(product)
}

/// `dehydrateProduct()`.
fn dehydrate_product(_: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    Ok(match product.clone() {
        Value::Null => Value::Null,
        object => object.call("getId", &[])?,
    })
}
