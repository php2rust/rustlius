//! `CustomerType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/CustomerType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\CustomerType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("getParent(): string", get_parent)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("firstName"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.customer.first_name", "required" => false])])?.call("add", &[&Value::from("lastName"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.customer.last_name", "required" => false])])?.call("add", &[&Value::from("user"), &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\ShopUserType"), &Value::from(php_array!["constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?]), "required" => false])])?;
    builder.call(
        "addEventSubscriber",
        &[&construct(
            r"Sylius\Bundle\AdminBundle\Form\EventSubscriber\AddUserFormSubscriber",
            &[],
        )?],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_customer".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CustomerBundle\Form\Type\CustomerType".into())
}
