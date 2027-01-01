//! `ProductVariantFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Factory/ProductVariantFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Factory\ProductVariantFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Product\Factory\ProductVariantFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Product\Model\ProductInterface",
            r"Sylius\Component\Product\Model\ProductVariantInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $factory")
        .method("__construct(FactoryInterface $factory)", constructor)
        .method("createNew(): ProductVariantInterface", create_new)
        .method(
            "createForProduct(ProductInterface $product): ProductVariantInterface",
            create_for_product,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("factory")?.call("createNew", &[])
}

/// `createForProduct()`.
fn create_for_product(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let variant = this.call("createNew", &[])?;
    variant.call("setProduct", &[product])?;
    Ok(variant)
}
