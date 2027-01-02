//! `AbstractConfigurableShippingMethodElementType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/AbstractConfigurableShippingMethodElementType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ShippingBundle\Form\Type\AbstractConfigurableShippingMethodElementType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Form\Registry\FormTypeRegistryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private FormTypeRegistryInterface $formTypeRegistry")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, FormTypeRegistryInterface \
                 $formTypeRegistry)",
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
        .method(
            "protected addConfigurationFields(\
                 FormInterface $form, string $configurationType): void",
            add_configuration_fields,
        )
        .method(
            "protected getRegistryIdentifier(FormInterface $form, mixed $data = null): ?string",
            get_registry_identifier,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("formTypeRegistry", args[2].clone())?;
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
    let options = &args[1];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "buildForm",
        &[builder, options],
    )?;
    builder
        .call(
            "addEventListener",
            &[&Value::from("form.pre_set_data"), &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let event = &args[0];
                    let type_ = this.call(
                        "getRegistryIdentifier",
                        &[&event.call("getForm", &[])?, &event.call("getData", &[])?],
                    )?;
                    if type_.is_null() {
                        return Ok(Value::Null);
                    }
                    this.call(
                        "addConfigurationFields",
                        &[
                            &event.call("getForm", &[])?,
                            &this
                                .get("formTypeRegistry")?
                                .call("get", &[&type_, &Value::from("default")])?,
                        ],
                    )?;
                    Ok(Value::Null)
                })
            }],
        )?
        .call(
            "addEventListener",
            &[&Value::from("form.post_set_data"), &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let event = &args[0];
                    let type_ = this.call(
                        "getRegistryIdentifier",
                        &[&event.call("getForm", &[])?, &event.call("getData", &[])?],
                    )?;
                    if type_.is_null() {
                        return Ok(Value::Null);
                    }
                    event
                        .call("getForm", &[])?
                        .call("get", &[&Value::from("type")])?
                        .call("setData", &[&type_])?;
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
                    let data = event.call("getData", &[])?;
                    if !data.has_item(&Value::from("type"))?
                        || same(&data.item(&Value::from("type"))?, &Value::from(""))
                    {
                        return Ok(Value::Null);
                    }
                    this.call(
                        "addConfigurationFields",
                        &[
                            &event.call("getForm", &[])?,
                            &this.get("formTypeRegistry")?.call(
                                "get",
                                &[&data.item(&Value::from("type"))?, &Value::from("default")],
                            )?,
                        ],
                    )?;
                    Ok(Value::Null)
                })
            }],
        )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "configureOptions",
        &[resolver],
    )?;
    resolver
        .call(
            "setDefault",
            &[&Value::from("configuration_type"), &Value::Null],
        )?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("configuration_type"),
                &Value::from(php_array!["string", "null"]),
            ],
        )?;
    Ok(Value::Null)
}

/// `addConfigurationFields()`.
fn add_configuration_fields(_: &Value, args: &[Value]) -> Outcome {
    let form = &args[0];
    let configuration_type = &args[1];
    form.call(
        "add",
        &[
            &Value::from("configuration"),
            configuration_type,
            &Value::from(php_array!["label" => false]),
        ],
    )?;
    Ok(Value::Null)
}

/// `getRegistryIdentifier()`.
fn get_registry_identifier(_: &Value, args: &[Value]) -> Outcome {
    let form = &args[0];
    let data = &args[1];
    if data.is_a(r"Sylius\Component\Shipping\Model\ConfigurableShippingMethodElementInterface")
        && !data.call("getType", &[])?.is_null()
    {
        return data.call("getType", &[]);
    }
    if form
        .call("getConfig", &[])?
        .call("hasOption", &[&Value::from("configuration_type")])?
        .is_truthy()
    {
        return form
            .call("getConfig", &[])?
            .call("getOption", &[&Value::from("configuration_type")]);
    }
    Ok(Value::Null)
}
