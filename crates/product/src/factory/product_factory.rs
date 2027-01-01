//! `ProductFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Factory/ProductFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Factory\ProductFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Product\Factory\ProductFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Sylius\Resource\Factory\TranslatableFactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Product\Model\ProductInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $factory")
        .property("private FactoryInterface $variantFactory")
        .method(
            "__construct(FactoryInterface $factory, FactoryInterface $variantFactory)",
            constructor,
        )
        .method("createNew(): ProductInterface", create_new)
        .method("createWithVariant(): ProductInterface", create_with_variant)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    this.set("variantFactory", args[1].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("factory")?.call("createNew", &[])
}

/// `createWithVariant()`.
fn create_with_variant(this: &Value, _: &[Value]) -> Outcome {
    let variant = this.get("variantFactory")?.call("createNew", &[])?;
    let product = this.get("factory")?.call("createNew", &[])?;
    product.call("addVariant", &[&variant])?;
    Ok(product)
}
