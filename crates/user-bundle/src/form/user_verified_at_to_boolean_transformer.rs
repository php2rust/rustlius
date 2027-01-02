//! `UserVerifiedAtToBooleanTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Form/UserVerifiedAtToBooleanTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Form\UserVerifiedAtToBooleanTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .method("transform(mixed $value): mixed", transform)
        .method("reverseTransform(mixed $value): mixed", reverse_transform)
        .register();
}

/// `transform()`.
fn transform(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    Ok(Value::from(value.is_truthy()))
}

/// `reverseTransform()`.
fn reverse_transform(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    Ok(if value.is_truthy() {
        construct("DateTime", &[])?
    } else {
        Value::Null
    })
}
