//! `CustomerInitializer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Initializer/CustomerInitializer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Validator\Initializer\CustomerInitializer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Validator\ObjectInitializerInterface"])
        .import(&[r"Sylius\Component\User\Canonicalizer\CanonicalizerInterface"])
        .property("private CanonicalizerInterface $canonicalizer")
        .method(
            "__construct(CanonicalizerInterface $canonicalizer)",
            constructor,
        )
        .method("initialize(mixed $object): void", initialize)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("canonicalizer", args[0].clone())?;
    Ok(Value::Null)
}

/// `initialize()`.
fn initialize(this: &Value, args: &[Value]) -> Outcome {
    let object = &args[0];
    if object.is_a(r"Sylius\Component\Core\Model\CustomerInterface") {
        let email_canonical = this
            .get("canonicalizer")?
            .call("canonicalize", &[&object.call("getEmail", &[])?])?;
        object.call("setEmailCanonical", &[&email_canonical])?;
    }
    Ok(Value::Null)
}
