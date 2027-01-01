//! `ChosenPaymentRequestActionEligibilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/ChosenPaymentRequestActionEligibilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChosenPaymentRequestActionEligibilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Validator\ConstraintValidator")
.import(&[r"Sylius\Bundle\PaymentBundle\CommandProvider\ServiceProviderAwareCommandProviderInterface", r"Sylius\Bundle\PaymentBundle\Provider\GatewayFactoryNameProviderInterface", r"Sylius\Component\Core\Repository\PaymentMethodRepositoryInterface", r"Symfony\Component\Validator\Constraint"])
.property("private PaymentMethodRepositoryInterface $paymentMethodRepository")
.property("private ServiceProviderAwareCommandProviderInterface $gatewayFactoryCommandProvider")
.property("private GatewayFactoryNameProviderInterface $gatewayFactoryNameProvider")
.property("private array $shopAllowedActions")
.method("__construct(\
                 PaymentMethodRepositoryInterface $paymentMethodRepository, \
                 ServiceProviderAwareCommandProviderInterface $gatewayFactoryCommandProvider, \
                 GatewayFactoryNameProviderInterface $gatewayFactoryNameProvider, array \
                 $shopAllowedActions = [])", constructor)
.method("validate(mixed $value, Constraint $constraint): void", validate)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodRepository", args[0].clone())?;
    this.set("gatewayFactoryCommandProvider", args[1].clone())?;
    this.set("gatewayFactoryNameProvider", args[2].clone())?;
    this.set("shopAllowedActions", args[3].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Payment\AddPaymentRequest"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ApiBundle\Validator\Constraints\ChosenPaymentRequestActionEligibility",
        ),
    ])?;
    if value.get("action")?.is_null() {
        return Ok(Value::Null);
    }
    if !php::in_array(&[
        &value.get("action")?,
        &this.get("shopAllowedActions")?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("notAllowedMessage")?,
                &Value::from(php_array!["%action%" => value.get("action")?]),
            ],
        )?;
        return Ok(Value::Null);
    }
    let payment_method = this.get("paymentMethodRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => value.get("paymentMethodCode")?],
        )],
    )?;
    if (match payment_method.clone() {
        Value::Null => Value::Null,
        object => object.call("getGatewayConfig", &[])?,
    })
    .is_null()
    {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("notExistMessage")?,
                &Value::from(php_array!["%code%" => value.get("paymentMethodCode")?]),
            ],
        )?;
        return Ok(Value::Null);
    }
    let factory_name = this
        .get("gatewayFactoryNameProvider")?
        .call("provide", &[&payment_method])?;
    let gateway_factory_command_provider = this
        .get("gatewayFactoryCommandProvider")?
        .call("getCommandProvider", &[&factory_name])?;
    if gateway_factory_command_provider.is_null() {
        this.get("context")?.call("addViolation", &[&constraint.get("notAvailableMessage")?, &Value::from(php_array!["%code%" => value.get("paymentMethodCode")?, "%id%" => value.get("paymentId")?])])?;
    }
    if !gateway_factory_command_provider.is_a(
        r"Sylius\Bundle\PaymentBundle\CommandProvider\ServiceProviderAwareCommandProviderInterface",
    ) {
        return Ok(Value::Null);
    }
    let actions_command_provider =
        gateway_factory_command_provider.call("getCommandProvider", &[&value.get("action")?])?;
    if !actions_command_provider.is_null() {
        return Ok(Value::Null);
    }
    this.get("context")?.call("addViolation", &[&constraint.get("notAvailableMessage")?, &Value::from(php_array!["%code%" => value.get("paymentMethodCode")?, "%id%" => value.get("paymentId")?])])?;
    Ok(Value::Null)
}
