//! `AddressType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/Type/AddressType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Form\Type\AddressType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Symfony\Component\EventDispatcher\EventSubscriberInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private EventSubscriberInterface $buildAddressFormSubscriber")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, EventSubscriberInterface \
                 $buildAddressFormSubscriber)",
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
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("buildAddressFormSubscriber", args[2].clone())?;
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
    builder
        .call(
            "add",
            &[
                &Value::from("firstName"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.address.first_name"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("lastName"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.address.last_name"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("phoneNumber"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(
                    php_array!["required" => false, "label" => "sylius.form.address.phone_number"],
                ),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("company"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(
                    php_array!["required" => false, "label" => "sylius.form.address.company"],
                ),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("countryCode"),
                &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\CountryCodeChoiceType"),
                &Value::from(
                    php_array!["label" => "sylius.form.address.country", "enabled" => true],
                ),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("street"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.address.street"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("city"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.address.city"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("postcode"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.address.postcode"]),
            ],
        )?;
    if options
        .item(&Value::from("add_build_address_form_subscriber"))?
        .is_truthy()
    {
        builder.call(
            "addEventSubscriber",
            &[&this.get("buildAddressFormSubscriber")?],
        )?;
    }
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
    resolver.call("setDefaults", &[&Value::from(php_array!["validation_groups" => { let this = this.clone(); php::lazy_option(move |args| { let this = &this; let options = &args[0];
if options.item(&Value::from("shippable"))?.is_truthy() {
return php::array_merge(&[&this.get("validationGroups")?, &Value::from(php_array!["shippable"])]);
}
this.get("validationGroups")
 }) }, "shippable" => false, "add_build_address_form_subscriber" => true])])?.call("setAllowedTypes", &[&Value::from("shippable"), &Value::from("bool")])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_address".into())
}
