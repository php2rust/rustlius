//! `CatalogPromotionScopeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/CatalogPromotionScopeType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\CatalogPromotionScopeType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormEvent",
        ])
        .property("private array $scopeConfigurationTypes")
        .method(
            "__construct(iterable $scopeConfigurationTypes)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .method(
            "private addScopeToForm(FormEvent $event): void",
            add_scope_to_form,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let scope_configuration_types = &args[0];
    for (type_, form_type) in scope_configuration_types.pairs()? {
        this.assign_item(
            "scopeConfigurationTypes",
            &[Some(type_.clone())],
            php::class_of(&form_type),
        )?;
    }
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call(
        "add",
        &[
            &Value::from("type"),
            &Value::from(r"Symfony\Component\Form\Extension\Core\Type\HiddenType"),
        ],
    )?;
    builder
        .call(
            "addEventListener",
            &[&Value::from("form.pre_set_data"), &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let event = &args[0];
                    this.call("addScopeToForm", &[event])?;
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
                    this.call("addScopeToForm", &[event])?;
                    Ok(Value::Null)
                })
            }],
        )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\PromotionBundle\Form\Type\CatalogPromotionScopeType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_catalog_promotion_scope".into())
}

/// `addScopeToForm()`.
fn add_scope_to_form(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let data = event.call("getData", &[])?;
    if data.is_null() {
        return Ok(Value::Null);
    }
    let data_type = if data.is_a(r"Sylius\Component\Promotion\Model\CatalogPromotionScopeInterface")
    {
        data.call("getType", &[])?
    } else {
        data.item(&Value::from("type"))?
    };
    let scope_configuration_type = this.get("scopeConfigurationTypes")?.item(&data_type)?;
    let form = event.call("getForm", &[])?;
    form.call(
        "add",
        &[&Value::from("configuration"), &scope_configuration_type],
    )?;
    Ok(Value::Null)
}
