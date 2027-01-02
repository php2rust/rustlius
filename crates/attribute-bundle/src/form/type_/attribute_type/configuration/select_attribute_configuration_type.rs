//! `SelectAttributeConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type/AttributeType/Configuration/SelectAttributeConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType\Configuration\SelectAttributeConfigurationType";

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
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("choices"), &Value::from(r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType\Configuration\SelectAttributeChoicesCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType\Configuration\SelectAttributeValueTranslationsType", "label" => "sylius.form.attribute_type_configuration.select.values", "allow_add" => true, "allow_delete" => true, "required" => false, "entry_options" => Value::from(php_array!["entry_type" => r"Symfony\Component\Form\Extension\Core\Type\TextType"])])])?.call("add", &[&Value::from("multiple"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.attribute_type_configuration.select.multiple"])])?.call("add", &[&Value::from("min"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\NumberType"), &Value::from(php_array!["label" => "sylius.form.attribute_type_configuration.select.min", "required" => false])])?.call("add", &[&Value::from("max"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\NumberType"), &Value::from(php_array!["label" => "sylius.form.attribute_type_configuration.select.max", "required" => false])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_attribute_type_configuration_select".into())
}
