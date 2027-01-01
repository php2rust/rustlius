//! `ProductAttributeValue`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/ProductAttributeValue.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\ProductAttributeValue";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Attribute\Model\AttributeValue")
        .implements(&[r"Sylius\Component\Product\Model\ProductAttributeValueInterface"])
        .method("getProduct(): ?ProductInterface", get_product)
        .method("setProduct(?ProductInterface $product): void", set_product)
        .register();
}

/// `getProduct()`.
fn get_product(this: &Value, _: &[Value]) -> Outcome {
    let subject = this.call_of(
        r"Sylius\Component\Attribute\Model\AttributeValue",
        "getSubject",
        &[],
    )?;
    assert::null_or_is_instance_of(&[
        &subject,
        &Value::from(r"Sylius\Component\Product\Model\ProductInterface"),
    ])?;
    Ok(subject)
}

/// `setProduct()`.
fn set_product(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    this.call_of(
        r"Sylius\Component\Attribute\Model\AttributeValue",
        "setSubject",
        &[product],
    )?;
    Ok(Value::Null)
}
