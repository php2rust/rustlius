//! `CurrencyType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Form/Type/CurrencyType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CurrencyBundle\Form\Type\CurrencyType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call(
        "addEventSubscriber",
        &[&construct(
            r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber",
            &[
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CurrencyType"),
                &Value::from(php_array!["label" => "sylius.form.currency.code"]),
            ],
        )?],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_currency".into())
}
