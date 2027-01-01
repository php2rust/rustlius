//! `GatewayConfigGroupsGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator/GroupsGenerator/GatewayConfigGroupsGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PaymentBundle\Validator\GroupsGenerator\GatewayConfigGroupsGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\PaymentBundle\Validator\GroupsGenerator\GatewayConfigGroupsGeneratorInterface"])
.import(&[r"Sylius\Component\Payment\Model\GatewayConfigInterface"])
.property("private array $defaultValidationGroups")
.property("private array $validationGroups")
.method("__construct(array $defaultValidationGroups, array $validationGroups)", constructor)
.method("__invoke(GatewayConfigInterface $gatewayConfig): array", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("defaultValidationGroups", args[0].clone())?;
    this.set("validationGroups", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let gateway_config = &args[0];
    if gateway_config.call("getFactoryName", &[])?.is_null() {
        return this.get("defaultValidationGroups");
    }
    Ok(
        match this
            .get("validationGroups")?
            .item(&gateway_config.call("getFactoryName", &[])?)?
        {
            Value::Null => this.get("defaultValidationGroups")?,
            value => value,
        },
    )
}
