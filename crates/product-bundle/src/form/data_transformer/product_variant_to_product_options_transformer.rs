//! `ProductVariantToProductOptionsTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/DataTransformer/ProductVariantToProductOptionsTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ProductBundle\Form\DataTransformer\ProductVariantToProductOptionsTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .import(&[
            r"Sylius\Component\Product\Model\ProductInterface",
            r"Sylius\Component\Product\Model\ProductVariantInterface",
        ])
        .property("private ProductInterface $product")
        .method("__construct(ProductInterface $product)", constructor)
        .method("transform($value): array", transform)
        .method(
            "reverseTransform($value): ?ProductVariantInterface",
            reverse_transform,
        )
        .method(
            "private matches(array $optionValues): ProductVariantInterface",
            matches,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("product", args[0].clone())?;
    Ok(Value::Null)
}

/// `transform()`.
fn transform(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() {
        return Ok(Value::from(PhpArray::new()));
    }
    if !value.is_a(r"Sylius\Component\Product\Model\ProductVariantInterface") {
        return Err(php::exception(
            r"Symfony\Component\Form\Exception\UnexpectedTypeException",
            &[
                value,
                &Value::from(r"Sylius\Component\Product\Model\ProductVariantInterface"),
            ],
        )?);
    }
    php::array_combine(&[
        &php::array_map(&[
            &php::closure(move |args| {
                let product_option_value = &args[0];
                php::strval(&product_option_value.call("getOptionCode", &[])?)
            }),
            &value.call("getOptionValues", &[])?.call("toArray", &[])?,
        ])?,
        &value.call("getOptionValues", &[])?.call("toArray", &[])?,
    ])
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() || same(&Value::from(""), value) {
        return Ok(Value::Null);
    }
    if !php::is_array(&[value])?.is_truthy()
        && !value.is_a("Traversable")
        && !value.is_a("ArrayAccess")
    {
        return Err(php::exception(
            r"Symfony\Component\Form\Exception\UnexpectedTypeException",
            &[value, &Value::from(r"\Traversable or \ArrayAccess")],
        )?);
    }
    this.call(
        "matches",
        &[&if php::is_array(&[value])?.is_truthy() {
            value.clone()
        } else {
            php::iterator_to_array(&[value])?
        }],
    )
}

/// `matches()`.
fn matches(this: &Value, args: &[Value]) -> Outcome {
    let option_values = &args[0];
    for (_, variant) in this.get("product")?.call("getVariants", &[])?.pairs()? {
        if has_every_option(&variant, option_values)? {
            return Ok(variant);
        }
    }
    Err(php::exception(
        r"Symfony\Component\Form\Exception\TransformationFailedException",
        &[&php::sprintf(&[
            &Value::from("Variant \"%s\" not found for product %s"),
            &if !option_values.item(&Value::from(0))?.is_truthy() {
                "".into()
            } else {
                option_values.item(&Value::from(0))?.call("getCode", &[])?
            },
            &this.get("product")?.call("getCode", &[])?,
        ])?],
    )?)
}

/// The inner loop of `matches()`.
fn has_every_option(variant: &Value, option_values: &Value) -> Result<bool, Thrown> {
    for (_, option_value) in option_values.pairs()? {
        if option_value.is_null()
            || !variant
                .call("hasOptionValue", &[&option_value])?
                .is_truthy()
        {
            return Ok(false);
        }
    }
    Ok(true)
}
