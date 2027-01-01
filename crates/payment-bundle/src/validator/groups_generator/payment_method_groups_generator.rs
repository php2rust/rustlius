//! `PaymentMethodGroupsGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator/GroupsGenerator/PaymentMethodGroupsGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PaymentBundle\Validator\GroupsGenerator\PaymentMethodGroupsGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\PaymentBundle\Validator\GroupsGenerator\PaymentMethodGroupsGeneratorInterface"])
.import(&[r"Sylius\Component\Payment\Model\PaymentMethodInterface"])
.property("private array $defaultValidationGroups")
.property("private GatewayConfigGroupsGeneratorInterface $gatewayConfigGroupsGenerator")
.method("__construct(\
                 array $defaultValidationGroups, GatewayConfigGroupsGeneratorInterface \
                 $gatewayConfigGroupsGenerator)", constructor)
.method("__invoke(PaymentMethodInterface $paymentMethod): array", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("defaultValidationGroups", args[0].clone())?;
    this.set("gatewayConfigGroupsGenerator", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let payment_method = &args[0];
    let gateway_config = payment_method.call("getGatewayConfig", &[])?;
    if gateway_config.is_null() {
        return this.get("defaultValidationGroups");
    }
    php::array_unique(&[&php::array_merge(&[
        &this.get("defaultValidationGroups")?,
        &this
            .get("gatewayConfigGroupsGenerator")?
            .call("__invoke", &[&gateway_config])?,
    ])?])
}
