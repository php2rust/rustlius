//! `CheckoutCompletionValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/CheckoutCompletionValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\CheckoutCompletionValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private readonly OrderRepositoryInterface $orderRepository")
        .property("private readonly StateMachineInterface $stateMachine")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, StateMachineInterface \
                 $stateMachine)",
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
    this.set("orderRepository", args[0].clone())?;
    this.set("stateMachine", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Checkout\CompleteOrder"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\CheckoutCompletion"),
    ])?;
    let order = this.get("orderRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["tokenValue" => value.get("orderTokenValue")?],
        )],
    )?;
    assert::is_instance_of(&[
        &order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if this
        .get("stateMachine")?
        .call(
            "can",
            &[
                &order,
                &Value::from("sylius_order_checkout"),
                &Value::from("complete"),
            ],
        )?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("context")?.call("addViolation", &[&constraint.get("message")?, &Value::from(php_array!["%currentState%" => order.call("getCheckoutState", &[])?, "%possibleTransitions%" => php::implode(&[&Value::from(", "), &php::array_map(&[&php::closure(move |args| { let transition = &args[0];
transition.call("getName", &[])
 }), &this.get("stateMachine")?.call("getEnabledTransitions", &[&order, &Value::from("sylius_order_checkout")])?])?])?])])?;
    Ok(Value::Null)
}
