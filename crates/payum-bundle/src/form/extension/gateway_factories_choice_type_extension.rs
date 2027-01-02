//! `GatewayFactoriesChoiceTypeExtension`.
//!
//! Upstream: payum/payum-bundle/Form/Extension/GatewayFactoriesChoiceTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Payum\Bundle\PayumBundle\Form\Extension\GatewayFactoriesChoiceTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[
            r"Payum\Core\Registry\GatewayFactoryRegistryInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private GatewayFactoryRegistryInterface $gatewayFactoryRegistry")
        .setter(
            "__construct(GatewayFactoryRegistryInterface $gatewayFactoryRegistry)",
            "gatewayFactoryRegistry",
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getExtendedType(): string", get_extended_type)
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .register();
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    let options = resolver.call("getDefinedOptions", &[])?;
    if !options.item(&Value::from("choices"))?.is_truthy() {
        let mut choices = Value::from(PhpArray::new());
        for (name, _) in this
            .get("gatewayFactoryRegistry")?
            .call("getGatewayFactories", &[])?
            .pairs()?
        {
            php::assign(
                &mut choices,
                &[Some(php::concat(&[&Value::from("form.choice."), &name])?)],
                name.clone(),
            )?;
        }
        resolver.call("setDefaults", &[&Value::from(php_array!["choices" => choices.clone(), "choice_translation_domain" => "PayumBundle", "translation_domain" => "PayumBundle"])])?;
    }
    Ok(Value::Null)
}

/// `getExtendedType()`.
fn get_extended_type(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Payum\Bundle\PayumBundle\Form\Type\GatewayFactoriesChoiceType".into())
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Payum\Bundle\PayumBundle\Form\Type\GatewayFactoriesChoiceType"
    ]))
}
