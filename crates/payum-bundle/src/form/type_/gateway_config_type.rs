//! `GatewayConfigType`.
//!
//! Upstream: payum/payum-bundle/Form/Type/GatewayConfigType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Form\Type\GatewayConfigType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Payum\Core\Registry\GatewayFactoryRegistryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormEvent",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private GatewayFactoryRegistryInterface $registry")
        .setter(
            "__construct(GatewayFactoryRegistryInterface $registry)",
            "registry",
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "buildCredentials(FormEvent $event): void",
            build_credentials,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("gatewayName")])?.call(
        "add",
        &[
            &Value::from("factoryName"),
            &Value::from(r"Payum\Bundle\PayumBundle\Form\Type\GatewayFactoriesChoiceType"),
        ],
    )?;
    builder.call(
        "addEventListener",
        &[
            &Value::from("form.pre_submit"),
            &Value::from(php_array![this.clone(), "buildCredentials"]),
        ],
    )?;
    builder.call(
        "addEventListener",
        &[
            &Value::from("form.pre_set_data"),
            &Value::from(php_array![this.clone(), "buildCredentials"]),
        ],
    )?;
    Ok(Value::Null)
}

/// `buildCredentials()`.
fn build_credentials(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let mut data = event.call("getData", &[])?;
    if data.is_null() {
        return Ok(Value::Null);
    }
    let mut property_path = if php::is_array(&[&data])?.is_truthy() {
        "[factoryName]".into()
    } else {
        "factoryName".into()
    };
    let factory_name = call_static(
        r"Symfony\Component\PropertyAccess\PropertyAccess",
        "createPropertyAccessor",
        &[],
    )?
    .call("getValue", &[&data, &property_path])?;
    if !factory_name.is_truthy() {
        return Ok(Value::Null);
    }
    let form = event.call("getForm", &[])?;
    form.call(
        "add",
        &[
            &Value::from("config"),
            &Value::from(r"Symfony\Component\Form\Extension\Core\Type\FormType"),
        ],
    )?;
    let config_form = form.call("get", &[&Value::from("config")])?;
    let gateway_factory = this
        .get("registry")?
        .call("getGatewayFactory", &[&factory_name])?;
    let config = gateway_factory.call("createConfig", &[])?;
    property_path = if php::is_array(&[&data])?.is_truthy() {
        "[config]".into()
    } else {
        "config".into()
    };
    let first_time = Value::from(
        !call_static(
            r"Symfony\Component\PropertyAccess\PropertyAccess",
            "createPropertyAccessor",
            &[],
        )?
        .call("getValue", &[&data, &property_path])?
        .is_truthy(),
    );
    for (name, value) in config
        .item(&Value::from("payum.default_options"))?
        .pairs()?
    {
        property_path = if php::is_array(&[&data])?.is_truthy() {
            php::concat(&[&Value::from("[config]["), &name, &Value::from("]")])?
        } else {
            php::concat(&[&Value::from("config["), &name, &Value::from("]")])?
        };
        if first_time.is_truthy() {
            let accessor = call_static(
                r"Symfony\Component\PropertyAccess\PropertyAccess",
                "createPropertyAccessor",
                &[],
            )?;
            data = php::set_at_path(&accessor, &[&data, &property_path, &value])?;
        }
        let type_ = if php::is_bool(&[&value])?.is_truthy() {
            r"Symfony\Component\Form\Extension\Core\Type\CheckboxType".into()
        } else {
            r"Symfony\Component\Form\Extension\Core\Type\TextType".into()
        };
        let mut options = Value::from(PhpArray::new());
        php::assign(
            &mut options,
            &[Some("required".into())],
            php::in_array(&[&name, &config.item(&Value::from("payum.required_options"))?])?,
        )?;
        config_form.call("add", &[&name, &type_, &options])?;
    }
    event.call("setData", &[&data])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(
            php_array!["data_class" => r"Payum\Core\Model\GatewayConfig"],
        )],
    )?;
    Ok(Value::Null)
}
