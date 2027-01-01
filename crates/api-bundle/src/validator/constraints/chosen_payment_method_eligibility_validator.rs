//! `ChosenPaymentMethodEligibilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ChosenPaymentMethodEligibilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChosenPaymentMethodEligibilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Core\Repository\PaymentMethodRepositoryInterface",
            r"Sylius\Component\Core\Repository\PaymentRepositoryInterface",
            r"Sylius\Component\Payment\Resolver\PaymentMethodsResolverInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private readonly PaymentRepositoryInterface $paymentRepository")
        .property("private readonly PaymentMethodRepositoryInterface $paymentMethodRepository")
        .property("private readonly PaymentMethodsResolverInterface $paymentMethodsResolver")
        .method(
            "__construct(\
                 PaymentRepositoryInterface $paymentRepository, \
                 PaymentMethodRepositoryInterface $paymentMethodRepository, \
                 PaymentMethodsResolverInterface $paymentMethodsResolver)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRepository", args[0].clone())?;
    this.set("paymentMethodRepository", args[1].clone())?;
    this.set("paymentMethodsResolver", args[2].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of_any(&[
        value,
        &Value::from(php_array![
            r"Sylius\Bundle\ApiBundle\Command\Checkout\ChoosePaymentMethod",
            r"Sylius\Bundle\ApiBundle\Command\Account\ChangePaymentMethod",
            r"Sylius\Bundle\ApiBundle\Command\Payment\AddPaymentRequest"
        ]),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChosenPaymentMethodEligibility",
        ),
    ])?;
    let payment_method = this.get("paymentMethodRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => value.get("paymentMethodCode")?],
        )],
    )?;
    if payment_method.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("notExistMessage")?,
                &Value::from(php_array!["%code%" => value.get("paymentMethodCode")?]),
            ],
        )?;
        return Ok(Value::Null);
    }
    let payment = this
        .get("paymentRepository")?
        .call("find", &[&value.get("paymentId")?])?;
    if payment.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[&constraint.get("paymentNotFoundMessage")?],
        )?;
        return Ok(Value::Null);
    }
    if !php::in_array(&[
        &payment_method,
        &this
            .get("paymentMethodsResolver")?
            .call("getSupportedMethods", &[&payment])?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("notAvailableMessage")?,
                &Value::from(php_array!["%name%" => payment_method.call("getName", &[])?]),
            ],
        )?;
    }
    Ok(Value::Null)
}
