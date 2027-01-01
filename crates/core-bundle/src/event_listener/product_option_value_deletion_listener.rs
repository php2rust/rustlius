//! `ProductOptionValueDeletionListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/ProductOptionValueDeletionListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\EventListener\ProductOptionValueDeletionListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Core\Repository\ProductVariantRepositoryInterface",
            r"Sylius\Component\Product\Model\ProductOptionValueInterface",
        ])
        .property("private ProductVariantRepositoryInterface $productVariantRepository")
        .method(
            "__construct(ProductVariantRepositoryInterface $productVariantRepository)",
            constructor,
        )
        .method(
            "preRemove(ProductOptionValueInterface $optionValue): void",
            pre_remove,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `preRemove()`.
fn pre_remove(this: &Value, args: &[Value]) -> Outcome {
    let option_value = &args[0];
    if ops::less(
        &Value::from(0),
        &this.get("productVariantRepository")?.call(
            "countByProductOptionValueId",
            &[&option_value.call("getId", &[])?],
        )?,
    ) {
        return Err(php::exception(
            r"Sylius\Component\Core\Exception\ResourceDeleteException",
            &[&Value::from("product option value")],
        )?);
    }
    Ok(Value::Null)
}
