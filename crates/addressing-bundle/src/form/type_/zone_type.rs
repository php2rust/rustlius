//! `ZoneType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/Type/ZoneType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Form\Type\ZoneType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private array $scopeChoices")
        .method(
            "__construct(string $dataClass, array $validationGroups, array $scopeChoices = [])",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method(
            "private getZoneMemberEntryType(string $zoneMemberType): string",
            get_zone_member_entry_type,
        )
        .method(
            "private getZoneMemberEntryOptions(string $zoneMemberType): array",
            get_zone_member_entry_options,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("scopeChoices", args[2].clone())?;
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
            "addEventSubscriber",
            &[&construct(
                r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber",
                &[],
            )?],
        )?
        .call(
            "add",
            &[
                &Value::from("name"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.zone.name"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("type"),
                &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\ZoneTypeChoiceType"),
                &Value::from(php_array!["disabled" => true]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("priority"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"),
                &Value::from(
                    php_array!["label" => "sylius.form.zone.priority", "required" => true],
                ),
            ],
        )?;
    if this.get("scopeChoices")?.is_truthy() {
        builder.call("add", &[&Value::from("scope"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"), &Value::from(php_array!["choices" => php::array_flip(&[&this.get("scopeChoices")?])?, "label" => "sylius.form.zone.scope", "placeholder" => Value::Null, "required" => false])])?;
    }
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let event = &args[0];
let zone = event.call("getData", &[])?;
let mut entry_options = Value::from(php_array!["entry_type" => this.call("getZoneMemberEntryType", &[&zone.call("getType", &[])?])?, "entry_options" => this.call("getZoneMemberEntryOptions", &[&zone.call("getType", &[])?])?]);
if same(&zone.call("getType", &[])?, &Value::from("zone")) {
php::assign(&mut entry_options, &[Some("entry_options".into()), Some("choice_filter".into())], { let zone = zone.clone(); php::closure(move |args| { let sub_zone = &args[0];
Ok(Value::from(!sub_zone.is_null() && !same(&zone.call("getId", &[])?, &sub_zone.call("getId", &[])?)))
 }) })?;
}
event.call("getForm", &[])?.call("add", &[&Value::from("members"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\AddressingBundle\Form\Type\ZoneMemberType", "entry_options" => entry_options.clone(), "button_add_label" => "sylius.form.zone.add_member", "allow_add" => true, "allow_delete" => true, "by_reference" => false, "delete_empty" => true])])?;
Ok(Value::Null) }) }])?;
    if options
        .item(&Value::from("add_build_zone_form_subscriber"))?
        .is_truthy()
    {
        builder.call(
            "addEventSubscriber",
            &[&construct(
                r"Sylius\Bundle\AddressingBundle\Form\EventListener\BuildZoneFormSubscriber",
                &[],
            )?],
        )?;
    }
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_zone".into())
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "configureOptions",
        &[resolver],
    )?;
    resolver.call(
        "setDefaults",
        &[&Value::from(
            php_array!["add_build_zone_form_subscriber" => true],
        )],
    )?;
    Ok(Value::Null)
}

/// `getZoneMemberEntryType()`.
fn get_zone_member_entry_type(_: &Value, args: &[Value]) -> Outcome {
    let zone_member_type = &args[0];
    let zone_member_entry_types = Value::from(
        php_array!["country" => r"Sylius\Bundle\AddressingBundle\Form\Type\CountryCodeChoiceType", "province" => r"Sylius\Bundle\AddressingBundle\Form\Type\ProvinceCodeChoiceType", "zone" => r"Sylius\Bundle\AddressingBundle\Form\Type\ZoneCodeChoiceType"],
    );
    zone_member_entry_types.item(zone_member_type)
}

/// `getZoneMemberEntryOptions()`.
fn get_zone_member_entry_options(_: &Value, args: &[Value]) -> Outcome {
    let zone_member_type = &args[0];
    let zone_member_entry_options = Value::from(
        php_array!["country" => Value::from(php_array!["label" => "sylius.form.zone.types.country", "enabled" => false, "attr" => Value::from(php_array!["class" => "country_search_dropdown ui fluid search selection dropdown"])]), "province" => Value::from(php_array!["label" => "sylius.form.zone.types.province"]), "zone" => Value::from(php_array!["label" => "sylius.form.zone.types.zone"])],
    );
    zone_member_entry_options.item(zone_member_type)
}
