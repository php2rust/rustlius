//! `ZoneType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/ZoneType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\ZoneType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &php::closure(move |args| { let event = &args[0];
let entry_options = event.call("getForm", &[])?.call("get", &[&Value::from("members")])?.call("getConfig", &[])?.call("getOptions", &[])?.item(&Value::from("entry_options"))?;
event.call("getForm", &[])?.call("add", &[&Value::from("members"), &Value::from(r"Symfony\UX\LiveComponent\Form\Type\LiveCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\AddressingBundle\Form\Type\ZoneMemberType", "entry_options" => entry_options.clone(), "button_add_options" => Value::from(php_array!["label" => "sylius.form.zone.add_member"]), "allow_add" => true, "allow_delete" => true, "by_reference" => false, "delete_empty" => true])])?;
Ok(Value::Null) })])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\AddressingBundle\Form\Type\ZoneType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_zone".into())
}
