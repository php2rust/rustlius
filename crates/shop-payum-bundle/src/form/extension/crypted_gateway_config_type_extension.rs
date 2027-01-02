//! `CryptedGatewayConfigTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Form/Extension/CryptedGatewayConfigTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\Form\Extension\CryptedGatewayConfigTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[
            r"Payum\Core\Security\CypherInterface",
            r"Sylius\Bundle\PayumBundle\Checker\PayumGatewayConfigEncryptionCheckerInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property(
            "private readonly PayumGatewayConfigEncryptionCheckerInterface $encryptionChecker",
        )
        .property("private ?CypherInterface $cypher")
        .method(
            "__construct(\
                 PayumGatewayConfigEncryptionCheckerInterface $encryptionChecker, \
                 ?CypherInterface $cypher = null)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("encryptionChecker", args[0].clone())?;
    this.set("cypher", args[1].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    if this.get("cypher")?.is_null() {
        return Ok(Value::Null);
    }
    builder
        .call(
            "addEventListener",
            &[&Value::from("form.pre_set_data"), &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let event = &args[0];
                    let gateway_config = event.call("getData", &[])?;
                    if !this
                        .get("encryptionChecker")?
                        .call("isPayumEncryptionEnabled", &[&gateway_config])?
                        .is_truthy()
                    {
                        return Ok(Value::Null);
                    }
                    gateway_config.call("decrypt", &[&this.get("cypher")?])?;
                    event.call("setData", &[&gateway_config])?;
                    Ok(Value::Null)
                })
            }],
        )?
        .call(
            "addEventListener",
            &[&Value::from("form.submit"), &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let event = &args[0];
                    let gateway_config = event.call("getData", &[])?;
                    if !this
                        .get("encryptionChecker")?
                        .call("isPayumEncryptionEnabled", &[&gateway_config])?
                        .is_truthy()
                    {
                        return Ok(Value::Null);
                    }
                    gateway_config.call("encrypt", &[&this.get("cypher")?])?;
                    event.call("setData", &[&gateway_config])?;
                    Ok(Value::Null)
                })
            }],
        )?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\PaymentBundle\Form\Type\GatewayConfigType"
    ]))
}
