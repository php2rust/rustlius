//! `CustomerRegistrationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type/CustomerRegistrationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Form\Type\CustomerRegistrationType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options = []): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("getParent(): string", get_parent)
        .register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call_of(
        r"Symfony\Component\Form\AbstractType",
        "buildForm",
        &[builder, options],
    )?;
    builder.call("add", &[&Value::from("user"), &Value::from(r"Sylius\Bundle\ShopBundle\Form\Type\ShopUserRegistrationType"), &Value::from(php_array!["label" => false, "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?])])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shop_customer_registration".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CoreBundle\Form\Type\Customer\CustomerRegistrationType".into())
}
