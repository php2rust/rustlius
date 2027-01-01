//! `CollectionToStringTransformer`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/DataTransformer/CollectionToStringTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\CollectionToStringTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("private string $delimiter")
        .setter("__construct(string $delimiter)", "delimiter")
        .method("transform($value): string", transform)
        .method("reverseTransform($value): Collection", reverse_transform)
        .register();
}

/// `transform()`.
fn transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !value.is_a(r"Doctrine\Common\Collections\Collection") {
        return Err(php::exception(
            r"Symfony\Component\Form\Exception\TransformationFailedException",
            &[&php::sprintf(&[
                &Value::from("Expected \"%s\", but got \"%s\""),
                &Value::from(r"Doctrine\Common\Collections\Collection"),
                &if php::is_object(&[value])?.is_truthy() {
                    php::get_class(&[value])?
                } else {
                    php::gettype(&[value])?
                },
            ])?],
        )?);
    }
    if value.call("isEmpty", &[])?.is_truthy() {
        return Ok("".into());
    }
    php::implode(&[&this.get("delimiter")?, &value.call("toArray", &[])?])
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !php::is_string(&[value])?.is_truthy() {
        return Err(php::exception(
            r"Symfony\Component\Form\Exception\TransformationFailedException",
            &[&php::sprintf(&[
                &Value::from("Expected string, but got \"%s\""),
                &if php::is_object(&[value])?.is_truthy() {
                    php::get_class(&[value])?
                } else {
                    php::gettype(&[value])?
                },
            ])?],
        )?);
    }
    if same(&Value::from(""), value) {
        return Ok(collection::empty());
    }
    collection::from(&match php::explode(&[&this.get("delimiter")?, value])? {
        value if value.is_truthy() => value,
        _ => Value::from(PhpArray::new()),
    })
}
