//! `AttributeValueType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type/AttributeValueType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeValueType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Form\Registry\FormTypeRegistryInterface",
            r"Sylius\Component\Attribute\Model\AttributeInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\DataTransformerInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormInterface",
        ])
        .property("protected string $attributeChoiceType")
        .property("protected RepositoryInterface $attributeRepository")
        .property("protected RepositoryInterface $localeRepository")
        .property("protected FormTypeRegistryInterface $formTypeRegistry")
        .property("protected DataTransformerInterface $localeToCodeTransformer")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, string $attributeChoiceType, \
                 RepositoryInterface $attributeRepository, RepositoryInterface \
                 $localeRepository, FormTypeRegistryInterface $formTypeRegistry, \
                 DataTransformerInterface $localeToCodeTransformer)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "protected addValueField(\
                 FormInterface $form, AttributeInterface $attribute, ?string $localeCode = \
                 null): void",
            add_value_field,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("attributeChoiceType", args[2].clone())?;
    this.set("attributeRepository", args[3].clone())?;
    this.set("localeRepository", args[4].clone())?;
    this.set("formTypeRegistry", args[5].clone())?;
    this.set("localeToCodeTransformer", args[6].clone())?;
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
    builder
        .call(
            "add",
            &[
                &Value::from("localeCode"),
                &Value::from(r"Sylius\Bundle\LocaleBundle\Form\Type\LocaleChoiceType"),
            ],
        )?
        .call(
            "add",
            &[&Value::from("attribute"), &this.get("attributeChoiceType")?],
        )?
        .call(
            "addEventListener",
            &[&Value::from("form.pre_set_data"), &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let event = &args[0];
                    let attribute_value = event.call("getData", &[])?;
                    if !attribute_value
                        .is_a(r"Sylius\Component\Attribute\Model\AttributeValueInterface")
                    {
                        return Ok(Value::Null);
                    }
                    let attribute = attribute_value.call("getAttribute", &[])?;
                    if attribute.is_null() {
                        return Ok(Value::Null);
                    }
                    let locale_code = attribute_value.call("getLocaleCode", &[])?;
                    this.call(
                        "addValueField",
                        &[&event.call("getForm", &[])?, &attribute, &locale_code],
                    )?;
                    Ok(Value::Null)
                })
            }],
        )?
        .call(
            "addEventListener",
            &[&Value::from("form.pre_submit"), &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let event = &args[0];
                    let attribute_value = event.call("getData", &[])?;
                    let locale_code = attribute_value.item(&Value::from("localeCode"))?;
                    if !attribute_value.has_item(&Value::from("attribute"))? {
                        return Ok(Value::Null);
                    }
                    let attribute = this.get("attributeRepository")?.call(
                        "findOneBy",
                        &[&Value::from(
                            php_array!["code" => attribute_value.item(&Value::from("attribute"))?],
                        )],
                    )?;
                    if !attribute.is_a(r"Sylius\Component\Attribute\Model\AttributeInterface") {
                        return Ok(Value::Null);
                    }
                    this.call(
                        "addValueField",
                        &[&event.call("getForm", &[])?, &attribute, &locale_code],
                    )?;
                    Ok(Value::Null)
                })
            }],
        )?;
    builder.call("get", &[&Value::from("localeCode")])?.call(
        "addModelTransformer",
        &[&construct(
            r"Symfony\Component\Form\ReversedTransformer",
            &[&this.get("localeToCodeTransformer")?],
        )?],
    )?;
    Ok(Value::Null)
}

/// `addValueField()`.
fn add_value_field(this: &Value, args: &[Value]) -> Outcome {
    let form = &args[0];
    let attribute = &args[1];
    let locale_code = &args[2];
    form.call("add", &[&Value::from("value"), &this.get("formTypeRegistry")?.call("get", &[&attribute.call("getType", &[])?, &Value::from("default")])?, &Value::from(php_array!["auto_initialize" => false, "configuration" => attribute.call("getConfiguration", &[])?, "label" => attribute.call("getName", &[])?, "locale_code" => locale_code.clone()])])?;
    Ok(Value::Null)
}
