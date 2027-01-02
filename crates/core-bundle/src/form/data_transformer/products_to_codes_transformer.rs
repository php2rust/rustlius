//! `ProductsToCodesTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/DataTransformer/ProductsToCodesTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\DataTransformer\ProductsToCodesTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Core\Repository\ProductRepositoryInterface",
        ])
        .property("private ProductRepositoryInterface $productRepository")
        .method(
            "__construct(ProductRepositoryInterface $productRepository)",
            constructor,
        )
        .method("transform($value): Collection", transform)
        .method("reverseTransform($value): array", reverse_transform)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `transform()`.
fn transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    assert::null_or_is_array(&[value])?;
    if !value.is_truthy() {
        return Ok(collection::empty());
    }
    collection::from(&this.get("productRepository")?.call(
        "findBy",
        &[&Value::from(php_array!["code" => value.clone()])],
    )?)
}

/// `reverseTransform()`.
fn reverse_transform(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Doctrine\Common\Collections\Collection"),
    ])?;
    let mut product_codes = Value::from(PhpArray::new());
    for (_, product) in value.pairs()? {
        php::assign(&mut product_codes, &[None], product.call("getCode", &[])?)?;
    }
    Ok(product_codes)
}
