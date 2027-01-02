//! `CustomerSimpleRegistrationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Customer/CustomerSimpleRegistrationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Form\Type\Customer\CustomerSimpleRegistrationType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private RepositoryInterface $customerRepository")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, RepositoryInterface \
                 $customerRepository)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options = []): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerRepository", args[2].clone())?;
    let data_class = &args[0];
    let validation_groups = &args[1];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("email"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\EmailType"), &Value::from(php_array!["label" => "sylius.form.customer.email"])])?.call("add", &[&Value::from("user"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\User\ShopUserRegistrationType"), &Value::from(php_array!["label" => false, "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?])])])?.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\CoreBundle\Form\EventSubscriber\CustomerRegistrationFormSubscriber", &[&this.get("customerRepository")?])?])?.call("setDataLocked", &[&Value::from(false)])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["data_class" => this.get("dataClass")?, "validation_groups" => this.get("validationGroups")?])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_customer_simple_registration".into())
}
