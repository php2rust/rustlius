//! `AbstractConfigurationCollectionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/Core/AbstractConfigurationCollectionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Form\Type\Core\AbstractConfigurationCollectionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\FormView",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("protected ServiceRegistryInterface $registry")
        .method(
            "__construct(ServiceRegistryInterface $registry)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "buildView(FormView $view, FormInterface $form, array $options): void",
            build_view,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("registry", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    let mut prototypes = Value::from(PhpArray::new());
    for (_, type_) in php::array_keys(&[&this.get("registry")?.call("all", &[])?])?.pairs()? {
        let form_builder = builder.call(
            "create",
            &[
                &options.item(&Value::from("prototype_name"))?,
                &options.item(&Value::from("entry_type"))?,
                &php::array_replace(&[
                    &options.item(&Value::from("entry_options"))?,
                    &Value::from(php_array!["configuration_type" => type_.clone()]),
                ])?,
            ],
        )?;
        php::assign(
            &mut prototypes,
            &[Some(type_.clone())],
            form_builder.call("getForm", &[])?,
        )?;
    }
    builder.call("setAttribute", &[&Value::from("prototypes"), &prototypes])?;
    Ok(Value::Null)
}

/// `buildView()`.
fn build_view(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let form = &args[1];
    view.assign_item(
        "vars",
        &[Some("prototypes".into())],
        Value::from(PhpArray::new()),
    )?;
    for (type_, prototype) in form
        .call("getConfig", &[])?
        .call("getAttribute", &[&Value::from("prototypes")])?
        .pairs()?
    {
        view.assign_item(
            "vars",
            &[Some("prototypes".into()), Some(type_.clone())],
            prototype.call("createView", &[view])?,
        )?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["allow_add" => true, "allow_delete" => true, "by_reference" => false, "error_bubbling" => false])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\CollectionType".into())
}
