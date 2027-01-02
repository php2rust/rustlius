//! `CustomerChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CustomerBundle/Form/Type/CustomerChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CustomerBundle\Form\Type\CustomerChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private RepositoryInterface $customerRepository")
        .method(
            "__construct(RepositoryInterface $customerRepository)",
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
    this.set("customerRepository", args[0].clone())?;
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
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => { let this = this.clone(); php::lazy_option(move |_| { let this = &this; this.get("customerRepository")?.call("findAll", &[])
 }) }, "choice_value" => "email", "choice_label" => php::closure(move |args| { let customer = &args[0];
php::sprintf(&[&Value::from("%s (%s)"), &customer.call("getFullName", &[])?, &customer.call("getEmail", &[])?])
 }), "choice_translation_domain" => false])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_customer_choice".into())
}
