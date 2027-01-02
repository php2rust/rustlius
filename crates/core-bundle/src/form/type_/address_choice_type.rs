//! `AddressChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/AddressChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\AddressChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Component\Core\Repository\AddressRepositoryInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private AddressRepositoryInterface $addressRepository")
        .method(
            "__construct(AddressRepositoryInterface $addressRepository)",
            constructor,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("addressRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => { let this = this.clone(); php::lazy_option(move |args| { let this = &this; let options = &args[0];
if options.item(&Value::from("customer"))?.is_null() {
return this.get("addressRepository")?.call("findAll", &[]);
}
this.get("addressRepository")?.call("findByCustomer", &[&options.item(&Value::from("customer"))?])
 }) }, "choice_value" => "id", "choice_translation_domain" => false, "customer" => Value::Null, "label" => false, "placeholder" => false])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_address_choice".into())
}
