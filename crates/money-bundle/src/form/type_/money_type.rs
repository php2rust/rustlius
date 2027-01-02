//! `MoneyType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/MoneyBundle/Form/Type/MoneyType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\MoneyBundle\Form\Type\MoneyType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\FormView",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "buildView(FormView $view, FormInterface $form, array $options): void",
            build_view,
        )
        .method("getParent(): string", get_parent)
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
    builder.call("resetViewTransformers", &[])?.call(
        "addViewTransformer",
        &[&construct(
            r"Sylius\Bundle\MoneyBundle\Form\DataTransformer\SyliusMoneyTransformer",
            &[
                &options.item(&Value::from("scale"))?,
                &options.item(&Value::from("grouping"))?,
                &Value::Null,
                &options.item(&Value::from("divisor"))?,
            ],
        )?],
    )?;
    Ok(Value::Null)
}

/// `buildView()`.
fn build_view(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let options = &args[2];
    view.assign_item(
        "vars",
        &[Some("currency".into())],
        options.item(&Value::from("currency"))?,
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\MoneyType".into())
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["divisor" => 100])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_money".into())
}
