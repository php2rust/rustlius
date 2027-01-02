//! `CatalogPromotionScopeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/CatalogPromotionScopeType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Form\Type\CatalogPromotionScopeType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormEvent",
        ])
        .property("private array $scopeTypes = []")
        .property("private array $scopeConfigurationTypes")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, iterable \
                 $scopeConfigurationTypes)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method(
            "private addScopeToForm(FormEvent $event): void",
            add_scope_to_form,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let data_class = &args[0];
    let validation_groups = &args[1];
    let scope_configuration_types = &args[2];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    for (type_, form_type) in scope_configuration_types.pairs()? {
        this.assign_item(
            "scopeConfigurationTypes",
            &[Some(type_.clone())],
            php::class_of(&form_type),
        )?;
        this.assign_item(
            "scopeTypes",
            &[Some(php::concat(&[
                &Value::from("sylius.form.catalog_promotion.scope."),
                &type_,
            ])?)],
            type_.clone(),
        )?;
    }
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let default_scope_type = php::current(&[&this.get("scopeTypes")?])?;
    let default_scope_configuration_type = this
        .get("scopeConfigurationTypes")?
        .item(&default_scope_type)?;
    builder
        .call(
            "add",
            &[
                &Value::from("type"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"),
                &Value::from(
                    php_array!["label" => "sylius.ui.type", "choices" => this.get("scopeTypes")?],
                ),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("configuration"),
                &default_scope_configuration_type,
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

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_catalog_promotion_scope".into())
}

/// `addScopeToForm()`.
fn add_scope_to_form(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let data = event.call("getData", &[])?;
    let form = event.call("getForm", &[])?;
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
    form.call(
        "add",
        &[&Value::from("configuration"), &scope_configuration_type],
    )?;
    Ok(Value::Null)
}
