//! `ProductImage`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ProductImage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ProductImage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Core\Model\Image")
        .implements(&[
            r"Sylius\Component\Core\Model\ProductImageInterface",
            r"Sylius\Component\Core\Model\PositionAwareInterface",
        ])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $productVariants")
        .property("protected ?int $position")
        .method("__construct()", constructor)
        .not_empty("hasProductVariants(): bool", "productVariants")
        .getter("getProductVariants(): Collection", "productVariants")
        .contains(
            "hasProductVariant(ProductVariantInterface $productVariant): bool",
            "productVariants",
        )
        .method(
            "addProductVariant(ProductVariantInterface $productVariant): void",
            add_product_variant,
        )
        .method(
            "removeProductVariant(ProductVariantInterface $productVariant): void",
            remove_product_variant,
        )
        .getter("getPosition(): ?int", "position")
        .setter("setPosition(?int $position): void", "position")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("productVariants", collection::empty())?;
    Ok(Value::Null)
}

/// `addProductVariant()`.
fn add_product_variant(this: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    this.get("productVariants")?
        .call("add", &[product_variant])?;
    Ok(Value::Null)
}

/// `removeProductVariant()`.
fn remove_product_variant(this: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    if this
        .call("hasProductVariant", &[product_variant])?
        .is_truthy()
    {
        this.get("productVariants")?
            .call("removeElement", &[product_variant])?;
    }
    Ok(Value::Null)
}
