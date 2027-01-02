//! `DisabledCsrfProtectionFormExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension/DisabledCsrfProtectionFormExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Form\Extension\DisabledCsrfProtectionFormExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[
            r"Symfony\Component\DependencyInjection\ContainerInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private readonly ContainerInterface $container")
        .method("__construct(ContainerInterface $container)", constructor)
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("container", args[0].clone())?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Symfony\Component\Form\Extension\Core\Type\FormType"
    ]))
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    let csrf_enabled = if this
        .get("container")?
        .call(
            "hasParameter",
            &[&Value::from("form.type_extension.csrf.enabled")],
        )?
        .is_truthy()
    {
        this.get("container")?.call(
            "getParameter",
            &[&Value::from("form.type_extension.csrf.enabled")],
        )?
    } else {
        Value::from(true)
    };
    if !csrf_enabled.is_truthy() {
        resolver.call(
            "setDefault",
            &[&Value::from("csrf_protection"), &Value::from(false)],
        )?;
    }
    Ok(Value::Null)
}
