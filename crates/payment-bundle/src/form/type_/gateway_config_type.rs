//! `GatewayConfigType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Form/Type/GatewayConfigType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Form\Type\GatewayConfigType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Form\Registry\FormTypeRegistryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private FormTypeRegistryInterface $gatewayConfigurationTypeRegistry")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, FormTypeRegistryInterface \
                 $gatewayConfigurationTypeRegistry)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("gatewayConfigurationTypeRegistry", args[2].clone())?;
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
                &Value::from("factoryName"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(
                    php_array!["label" => "sylius.form.gateway_config.type", "disabled" => true],
                ),
            ],
        )?
        .call(
            "addEventListener",
            &[&Value::from("form.pre_set_data"), &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let event = &args[0];
                    let gateway_config = event.call("getData", &[])?;
                    if !gateway_config
                        .is_a(r"Sylius\Component\Payment\Model\GatewayConfigInterface")
                    {
                        return Ok(Value::Null);
                    }
                    let factory_name = gateway_config.call("getFactoryName", &[])?;
                    assert::not_null(&[
                        &factory_name,
                        &Value::from("A factory name is required."),
                    ])?;
                    if !this
                        .get("gatewayConfigurationTypeRegistry")?
                        .call("has", &[&Value::from("gateway_config"), &factory_name])?
                        .is_truthy()
                    {
                        return Ok(Value::Null);
                    }
                    let config_type = this
                        .get("gatewayConfigurationTypeRegistry")?
                        .call("get", &[&Value::from("gateway_config"), &factory_name])?;
                    event.call("getForm", &[])?.call(
                        "add",
                        &[
                            &Value::from("config"),
                            &config_type,
                            &Value::from(php_array!["label" => false, "auto_initialize" => false]),
                        ],
                    )?;
                    Ok(Value::Null)
                })
            }],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_payment_gateway_config".into())
}
