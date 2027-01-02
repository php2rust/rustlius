//! `PromotionTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Extension/PromotionTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Extension\PromotionTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .property("private readonly array $ruleTypes")
        .property("private readonly array $actionTypes")
        .method(
            "__construct(array $ruleTypes, array $actionTypes)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("ruleTypes", args[0].clone())?;
    this.set("actionTypes", args[1].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("rules"), &Value::from(r"Symfony\UX\LiveComponent\Form\Type\LiveCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionRuleType", "allow_add" => true, "allow_delete" => true, "by_reference" => false, "button_add_type" => r"Sylius\Bundle\AdminBundle\Form\Type\AddButtonType", "button_add_options" => Value::from(php_array!["label" => "sylius.ui.add_rule", "types" => this.get("ruleTypes")?]), "button_delete_options" => Value::from(php_array!["label" => false])])])?.call("add", &[&Value::from("actions"), &Value::from(r"Symfony\UX\LiveComponent\Form\Type\LiveCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionActionType", "allow_add" => true, "allow_delete" => true, "by_reference" => false, "button_add_type" => r"Sylius\Bundle\AdminBundle\Form\Type\AddButtonType", "button_add_options" => Value::from(php_array!["label" => "sylius.ui.add_action", "types" => this.get("actionTypes")?]), "button_delete_options" => Value::from(php_array!["label" => false])])])?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionType"
    ]))
}
