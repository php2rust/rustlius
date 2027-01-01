//! `RecursiveTransformer`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/DataTransformer/RecursiveTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\RecursiveTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .import(&[
            r"Doctrine\Common\Collections\ReadableCollection",
            r"Symfony\Component\Form\DataTransformerInterface",
        ])
        .property("private DataTransformerInterface $decoratedTransformer")
        .setter(
            "__construct(DataTransformerInterface $decoratedTransformer)",
            "decoratedTransformer",
        )
        .method("transform($value): ReadableCollection", transform)
        .method(
            "reverseTransform($value): ReadableCollection",
            reverse_transform,
        )
        .method(
            "private assertTransformationValueType($value, string $expectedType): void",
            assert_transformation_value_type,
        )
        .register();
}

/// `transform()`.
fn transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() {
        return Ok(collection::empty());
    }
    this.call(
        "assertTransformationValueType",
        &[
            value,
            &Value::from(r"Doctrine\Common\Collections\Collection"),
        ],
    )?;
    value.call(
        "map",
        &[&{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let current_value = &args[0];
                this.get("decoratedTransformer")?
                    .call("transform", &[current_value])
            })
        }],
    )
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() {
        return Ok(collection::empty());
    }
    this.call(
        "assertTransformationValueType",
        &[
            value,
            &Value::from(r"Doctrine\Common\Collections\Collection"),
        ],
    )?;
    value.call(
        "map",
        &[&{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let current_value = &args[0];
                this.get("decoratedTransformer")?
                    .call("reverseTransform", &[current_value])
            })
        }],
    )
}

/// `assertTransformationValueType()`.
fn assert_transformation_value_type(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let expected_type = &args[1];
    if !value.is_a(&expected_type.text()?) {
        return Err(php::exception(
            r"Symfony\Component\Form\Exception\TransformationFailedException",
            &[&php::sprintf(&[
                &Value::from("Expected \"%s\", but got \"%s\""),
                expected_type,
                &if php::is_object(&[value])?.is_truthy() {
                    php::get_class(&[value])?
                } else {
                    php::gettype(&[value])?
                },
            ])?],
        )?);
    }
    Ok(Value::Null)
}
