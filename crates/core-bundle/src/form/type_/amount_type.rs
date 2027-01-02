//! `AmountType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/AmountType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\AmountType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    builder.call("add", &[&Value::from("amount"), &Value::from(r"Sylius\Bundle\MoneyBundle\Form\Type\MoneyType"), &Value::from(php_array!["label" => false, "currency" => options.item(&Value::from("channel"))?.call("getBaseCurrency", &[])?.call("getCode", &[])?, "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\NotBlank", &[&Value::Null, &Value::Null, &Value::Null, &Value::Null, &Value::from(php_array!["sylius"])])?, construct(r"Symfony\Component\Validator\Constraints\Type", &[&Value::from("integer"), &Value::Null, &Value::from(php_array!["sylius"])])?, construct(r"Symfony\Component\Validator\Constraints\GreaterThan", &[&Value::from(0), &Value::Null, &Value::Null, &Value::from(php_array!["sylius"])])?])])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call("setRequired", &[&Value::from("channel")])?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("channel"),
                &Value::from(php_array![r"Sylius\Component\Core\Model\ChannelInterface"]),
            ],
        )?
        .call(
            "setDefaults",
            &[&Value::from(
                php_array!["label" => php::lazy_option(move |args| { let options = &args[0];
                options.item(&Value::from("channel"))?.call("getName", &[])
                 })],
            )],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shipping_total".into())
}
