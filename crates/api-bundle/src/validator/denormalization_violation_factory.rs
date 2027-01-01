//! `DenormalizationViolationFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/DenormalizationViolationFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Validator\DenormalizationViolationFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"ApiPlatform\State\DenormalizationViolationFactoryInterface"])
        .import(&[
            r"ApiPlatform\Metadata\Operation",
            r"ApiPlatform\State\DenormalizationViolationFactoryInterface",
            r"Symfony\Component\Serializer\Exception\NotNormalizableValueException",
            r"Symfony\Component\Serializer\Exception\PartialDenormalizationException",
        ])
        .property("private DenormalizationViolationFactoryInterface $decoratedFactory")
        .method(
            "__construct(DenormalizationViolationFactoryInterface $decoratedFactory)",
            constructor,
        )
        .method(
            "handle(\
                 NotNormalizableValueException|PartialDenormalizationException $exception, \
                 Operation $operation): void",
            handle,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedFactory", args[0].clone())?;
    Ok(Value::Null)
}

/// `handle()`.
fn handle(this: &Value, args: &[Value]) -> Outcome {
    let exception = &args[0];
    let mut operation = args[1].clone();
    let mut validation_context = match operation.call("getValidationContext", &[])? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    if validation_context.has_item(&Value::from("groups"))?
        && !php::is_array(&[&validation_context.item(&Value::from("groups"))?])?.is_truthy()
    {
        php::unset(&mut validation_context, &Value::from("groups"))?;
        operation = operation.call("withValidationContext", &[&validation_context])?;
    }
    this.get("decoratedFactory")?
        .call("handle", &[exception, &operation])?;
    Ok(Value::Null)
}
