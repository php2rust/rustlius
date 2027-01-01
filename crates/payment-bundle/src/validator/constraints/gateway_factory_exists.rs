//! `GatewayFactoryExists`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator/Constraints/GatewayFactoryExists.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Validator\Constraints\GatewayFactoryExists";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("string $invalidGatewayFactory = 'sylius.gateway_config.invalid_gateway_factory'")
        .property("string $invalidGatewayFactoryMessage")
        .method(
            "__construct(\
                 ?array $options = null, string $invalidGatewayFactoryMessage = \
                 'sylius.gateway_config.invalid_gateway_factory', ?string \
                 $invalidGatewayFactory = null, ?array $groups = null, mixed $payload = null)",
            constructor,
        )
        .method("validatedBy(): string", validated_by)
        .method("getTargets(): string", get_targets)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("invalidGatewayFactoryMessage", args[1].clone())?;
    let options = &args[0];
    let mut invalid_gateway_factory = args[2].clone();
    let mut groups = args[3].clone();
    let mut payload = args[4].clone();
    if php::is_array(&[options])?.is_truthy() {
        php::trigger_deprecation(&[
            &Value::from("sylius/payment-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "Passing an array of options to configure the \"%s\" constraint is deprecated \
                 and will be removed in Sylius 3.0, use named arguments instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set(
            "invalidGatewayFactoryMessage",
            match options.item(&Value::from("invalidGatewayFactoryMessage"))? {
                Value::Null => this.get("invalidGatewayFactoryMessage")?,
                value => value,
            },
        )?;
        if invalid_gateway_factory.is_null() {
            invalid_gateway_factory = match options.item(&Value::from("invalidGatewayFactory"))? {
                Value::Null => Value::Null,
                value => value,
            };
        }
        if groups.is_null() {
            groups = match options.item(&Value::from("groups"))? {
                Value::Null => Value::Null,
                value => value,
            };
        }
        if payload.is_null() {
            payload = match options.item(&Value::from("payload"))? {
                Value::Null => Value::Null,
                value => value,
            };
        }
    }
    if !invalid_gateway_factory.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/payment-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "The \"invalidGatewayFactory\" option of the \"%s\" constraint is deprecated \
                 and will be removed in Sylius 3.0, use \"invalidGatewayFactoryMessage\" \
                 instead.",
            ),
            &php::class_of(this),
        ])?;
        this.set(
            "invalidGatewayFactoryMessage",
            invalid_gateway_factory.clone(),
        )?;
    }
    this.call_of(
        r"Symfony\Component\Validator\Constraint",
        "__construct",
        &[&Value::Null, &groups, &payload],
    )?;
    this.set(
        "invalidGatewayFactory",
        this.get("invalidGatewayFactoryMessage")?,
    )?;
    Ok(Value::Null)
}

/// `validatedBy()`.
fn validated_by(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_gateway_factory_exists_validator".into())
}

/// `getTargets()`.
fn get_targets(_: &Value, _: &[Value]) -> Outcome {
    Ok("property".into())
}
