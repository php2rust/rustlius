//! `PaymentMethodChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Form/Type/PaymentMethodChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Form\Type\PaymentMethodChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Component\Payment\Resolver\PaymentMethodsResolverInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private PaymentMethodsResolverInterface $paymentMethodsResolver")
        .property("private RepositoryInterface $paymentMethodRepository")
        .method(
            "__construct(\
                 PaymentMethodsResolverInterface $paymentMethodsResolver, RepositoryInterface \
                 $paymentMethodRepository)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodsResolver", args[0].clone())?;
    this.set("paymentMethodRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    if options.item(&Value::from("multiple"))?.is_truthy() {
        builder.call(
            "addModelTransformer",
            &[&construct(
                r"Symfony\Bridge\Doctrine\Form\DataTransformer\CollectionToArrayTransformer",
                &[],
            )?],
        )?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => { let this = this.clone(); php::lazy_option(move |args| { let this = &this; let options = &args[0];
if options.has_item(&Value::from("subject"))? {
return this.get("paymentMethodsResolver")?.call("getSupportedMethods", &[&options.item(&Value::from("subject"))?]);
}
this.get("paymentMethodRepository")?.call("findAll", &[])
 }) }, "choice_value" => "code", "choice_label" => "name", "choice_translation_domain" => false])])?.call("setDefined", &[&Value::from(php_array!["subject"])])?.call("setAllowedTypes", &[&Value::from("subject"), &Value::from(r"Sylius\Component\Payment\Model\PaymentInterface")])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_payment_method_choice".into())
}
