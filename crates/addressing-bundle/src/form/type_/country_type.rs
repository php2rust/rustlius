//! `CountryType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/Type/CountryType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Form\Type\CountryType";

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
    builder.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber", &[&Value::from(r"Symfony\Component\Form\Extension\Core\Type\CountryType")])?])?.call("add", &[&Value::from("provinces"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\AddressingBundle\Form\Type\ProvinceType", "allow_add" => true, "allow_delete" => true, "by_reference" => false, "button_add_label" => "sylius.form.country.add_province"])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_country".into())
}
