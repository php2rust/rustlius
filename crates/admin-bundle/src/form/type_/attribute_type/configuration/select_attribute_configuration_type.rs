//! `SelectAttributeConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/AttributeType/Configuration/SelectAttributeConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\AttributeType\Configuration\SelectAttributeConfigurationType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType\Configuration\SelectAttributeConfigurationType")
.import(&[r"Symfony\Component\Form\FormBuilderInterface"])
.method("buildForm(FormBuilderInterface $builder, array $options): void", build_form)
.method("getBlockPrefix(): string", get_block_prefix)
.register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call_of(r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType\Configuration\SelectAttributeConfigurationType", "buildForm", &[builder, options])?;
    builder.call("add", &[&Value::from("choices"), &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\AttributeType\Configuration\SelectAttributeChoicesCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType\Configuration\SelectAttributeValueTranslationsType", "label" => "sylius.form.attribute_type_configuration.select.values", "allow_add" => true, "allow_delete" => true, "required" => false, "entry_options" => Value::from(php_array!["entry_type" => r"Symfony\Component\Form\Extension\Core\Type\TextType"]), "button_add_options" => Value::from(php_array!["label" => "sylius.form.attribute_type_configuration.select.add_choice"])])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_attribute_type_configuration_select".into())
}
