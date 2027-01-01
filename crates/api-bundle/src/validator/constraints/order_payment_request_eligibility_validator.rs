//! `OrderPaymentRequestEligibilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/OrderPaymentRequestEligibilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\OrderPaymentRequestEligibilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Validator\ConstraintValidator")
.import(&[r"Sylius\Bundle\ApiBundle\Checker\OrderPaymentRequestEligibilityCheckerInterface", r"Sylius\Bundle\ApiBundle\Command\Payment\AddPaymentRequest", r"Sylius\Bundle\ApiBundle\Command\Payment\UpdatePaymentRequest", r"Sylius\Component\Core\Model\OrderInterface", r"Sylius\Component\Core\Repository\OrderRepositoryInterface", r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface", r"Symfony\Component\Validator\Constraint"])
.property("private readonly OrderRepositoryInterface $orderRepository")
.property("private readonly PaymentRequestRepositoryInterface $paymentRequestRepository")
.property("private readonly OrderPaymentRequestEligibilityCheckerInterface $orderPaymentRequestEligibilityChecker")
.method("__construct(\
                 OrderRepositoryInterface $orderRepository, PaymentRequestRepositoryInterface \
                 $paymentRequestRepository, OrderPaymentRequestEligibilityCheckerInterface \
                 $orderPaymentRequestEligibilityChecker)", constructor)
.method("validate(mixed $value, Constraint $constraint): void", validate)
.method("private validateAddPaymentRequest(\
                 AddPaymentRequest $value, OrderPaymentRequestEligibility $constraint): void", validate_add_payment_request)
.method("private validateUpdatePaymentRequest(\
                 UpdatePaymentRequest $value, OrderPaymentRequestEligibility $constraint): \
                 void", validate_update_payment_request)
.method("private validateOrderEligibility(\
                 OrderInterface $order, OrderPaymentRequestEligibility $constraint): void", validate_order_eligibility)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("paymentRequestRepository", args[1].clone())?;
    this.set("orderPaymentRequestEligibilityChecker", args[2].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\OrderPaymentRequestEligibility",
        ),
    ])?;
    if value.is_a(r"Sylius\Bundle\ApiBundle\Command\Payment\AddPaymentRequest") {
        this.call("validateAddPaymentRequest", &[value, constraint])?;
        return Ok(Value::Null);
    }
    if value.is_a(r"Sylius\Bundle\ApiBundle\Command\Payment\UpdatePaymentRequest") {
        this.call("validateUpdatePaymentRequest", &[value, constraint])?;
        return Ok(Value::Null);
    }
    assert::is_true(&[
        &Value::from(false),
        &php::sprintf(&[
            &Value::from("Expected an instance of %s or %s. Got: %s"),
            &Value::from(r"Sylius\Bundle\ApiBundle\Command\Payment\AddPaymentRequest"),
            &Value::from(r"Sylius\Bundle\ApiBundle\Command\Payment\UpdatePaymentRequest"),
            &php::get_debug_type(&[value])?,
        ])?,
    ])?;
    Ok(Value::Null)
}

/// `validateAddPaymentRequest()`.
fn validate_add_payment_request(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    let order = this.get("orderRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["tokenValue" => value.get("orderTokenValue")?],
        )],
    )?;
    if order.is_null() {
        return Ok(Value::Null);
    }
    this.call("validateOrderEligibility", &[&order, constraint])?;
    Ok(Value::Null)
}

/// `validateUpdatePaymentRequest()`.
fn validate_update_payment_request(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    let payment_request = this
        .get("paymentRequestRepository")?
        .call("find", &[&value.get("hash")?])?;
    if payment_request.is_null() {
        return Ok(Value::Null);
    }
    let payment = payment_request.call("getPayment", &[])?;
    let order = payment.call("getOrder", &[])?;
    if order.is_null() {
        return Ok(Value::Null);
    }
    this.call("validateOrderEligibility", &[&order, constraint])?;
    Ok(Value::Null)
}

/// `validateOrderEligibility()`.
fn validate_order_eligibility(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let constraint = &args[1];
    if !this
        .get("orderPaymentRequestEligibilityChecker")?
        .call("isEligible", &[order])?
        .is_truthy()
    {
        this.get("context")?
            .call("addViolation", &[&constraint.get("message")?])?;
    }
    Ok(Value::Null)
}
