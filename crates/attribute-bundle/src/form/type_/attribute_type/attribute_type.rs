//! `AttributeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type/AttributeType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Form\Registry\FormTypeRegistryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("protected string $attributeTranslationType")
        .property("protected FormTypeRegistryInterface $formTypeRegistry")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, string $attributeTranslationType, \
                 FormTypeRegistryInterface $formTypeRegistry)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("attributeTranslationType", args[2].clone())?;
    this.set("formTypeRegistry", args[3].clone())?;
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
    builder.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber", &[])?])?.call("add", &[&Value::from("translations"), &Value::from(r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceTranslationsType"), &Value::from(php_array!["entry_type" => this.get("attributeTranslationType")?, "label" => "sylius.form.attribute.translations"])])?.call("add", &[&Value::from("type"), &Value::from(r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeTypeChoiceType"), &Value::from(php_array!["label" => "sylius.form.attribute.type", "disabled" => true])])?.call("add", &[&Value::from("translatable"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.attribute.translatable"])])?;
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let event = &args[0];
let attribute = event.call("getData", &[])?;
if !attribute.is_a(r"Sylius\Component\Attribute\Model\AttributeInterface") {
return Ok(Value::Null);
}
if !this.get("formTypeRegistry")?.call("has", &[&attribute.call("getType", &[])?, &Value::from("configuration")])?.is_truthy() {
return Ok(Value::Null);
}
event.call("getForm", &[])?.call("add", &[&Value::from("configuration"), &this.get("formTypeRegistry")?.call("get", &[&attribute.call("getType", &[])?, &Value::from("configuration")])?, &Value::from(php_array!["auto_initialize" => false, "label" => "sylius.form.attribute_type.configuration"])])?;
Ok(Value::Null) }) }])?;
    Ok(Value::Null)
}
