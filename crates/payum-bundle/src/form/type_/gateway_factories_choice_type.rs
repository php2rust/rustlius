//! `GatewayFactoriesChoiceType`.
//!
//! Upstream: payum/payum-bundle/Form/Type/GatewayFactoriesChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Form\Type\GatewayFactoriesChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\OptionsResolver\OptionsResolver"])
        .property("protected $defaultChoices")
        .setter("__construct($defaultChoices)", "defaultChoices")
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): ?string", get_parent)
        .register();
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(
            php_array!["choices" => this.get("defaultChoices")?],
        )],
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}
