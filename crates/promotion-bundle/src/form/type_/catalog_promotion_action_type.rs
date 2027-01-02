//! `CatalogPromotionActionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/CatalogPromotionActionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Form\Type\CatalogPromotionActionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormEvent",
        ])
        .property("private array $actionTypes = []")
        .property("private array $actionConfigurationTypes")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, iterable \
                 $actionConfigurationTypes)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method(
            "private addConfigurationTypeToForm(FormEvent $event): void",
            add_configuration_type_to_form,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let data_class = &args[0];
    let validation_groups = &args[1];
    let action_configuration_types = &args[2];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    for (type_, form_type) in action_configuration_types.pairs()? {
        this.assign_item(
            "actionConfigurationTypes",
            &[Some(type_.clone())],
            php::class_of(&form_type),
        )?;
        this.assign_item(
            "actionTypes",
            &[Some(php::concat(&[
                &Value::from("sylius.form.catalog_promotion.action."),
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
    let default_action_type = php::current(&[&this.get("actionTypes")?])?;
    let default_action_configuration_type = this
        .get("actionConfigurationTypes")?
        .item(&default_action_type)?;
    builder
        .call(
            "add",
            &[
                &Value::from("type"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"),
                &Value::from(
                    php_array!["label" => "sylius.ui.type", "choices" => this.get("actionTypes")?],
                ),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("configuration"),
                &default_action_configuration_type,
                &Value::from(php_array!["label" => false]),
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
                    this.call("addConfigurationTypeToForm", &[event])?;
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
                    if data.is_null() {
                        return Ok(Value::Null);
                    }
                    let form = event.call("getForm", &[])?;
                    let form_data = form.call("getData", &[])?;
                    if !form_data.is_null()
                        && !same(
                            &form_data.call("getType", &[])?,
                            &data.item(&Value::from("type"))?,
                        )
                    {
                        form_data.call("setConfiguration", &[&Value::from(PhpArray::new())])?;
                    }
                    this.call("addConfigurationTypeToForm", &[event])?;
                    Ok(Value::Null)
                })
            }],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_catalog_promotion_action".into())
}

/// `addConfigurationTypeToForm()`.
fn add_configuration_type_to_form(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let data = event.call("getData", &[])?;
    if data.is_null() {
        return Ok(Value::Null);
    }
    let form = event.call("getForm", &[])?;
    let data_type =
        if data.is_a(r"Sylius\Component\Promotion\Model\CatalogPromotionActionInterface") {
            data.call("getType", &[])?
        } else {
            data.item(&Value::from("type"))?
        };
    let action_configuration_type = this.get("actionConfigurationTypes")?.item(&data_type)?;
    form.call(
        "add",
        &[
            &Value::from("configuration"),
            &action_configuration_type,
            &Value::from(php_array!["label" => false]),
        ],
    )?;
    Ok(Value::Null)
}
