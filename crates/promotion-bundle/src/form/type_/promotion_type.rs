//! `PromotionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/PromotionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .property("private string $promotionTranslationType")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, string $promotionTranslationType)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionTranslationType", args[2].clone())?;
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
    builder.call("add", &[&Value::from("name"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.promotion.name"])])?.call("add", &[&Value::from("translations"), &Value::from(r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceTranslationsType"), &Value::from(php_array!["entry_type" => this.get("promotionTranslationType")?, "label" => "sylius.form.promotion.translations"])])?.call("add", &[&Value::from("description"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextareaType"), &Value::from(php_array!["label" => "sylius.form.promotion.description", "required" => false])])?.call("add", &[&Value::from("exclusive"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.promotion.exclusive"])])?.call("add", &[&Value::from("appliesToDiscounted"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.promotion.applies_to_discounted", "help" => "sylius.form.promotion.applies_to_discounted_details"])])?.call("add", &[&Value::from("usageLimit"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["label" => "sylius.form.promotion.usage_limit", "required" => false, "attr" => Value::from(php_array!["min" => 1])])])?.call("add", &[&Value::from("startsAt"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateTimeType"), &Value::from(php_array!["label" => "sylius.form.promotion.starts_at", "date_widget" => "single_text", "time_widget" => "single_text", "required" => false])])?.call("add", &[&Value::from("endsAt"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateTimeType"), &Value::from(php_array!["label" => "sylius.form.promotion.ends_at", "date_widget" => "single_text", "time_widget" => "single_text", "required" => false])])?.call("add", &[&Value::from("priority"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["label" => "sylius.form.promotion.priority", "required" => false])])?.call("add", &[&Value::from("couponBased"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.promotion.coupon_based", "required" => false])])?.call("add", &[&Value::from("trackUsage"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.promotion.track_usage", "help" => "sylius.form.promotion.track_usage_details", "required" => false])])?.call("add", &[&Value::from("rules"), &Value::from(r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionRuleCollectionType"), &Value::from(php_array!["label" => "sylius.form.promotion.rules", "button_add_label" => "sylius.form.promotion.add_rule"])])?.call("add", &[&Value::from("actions"), &Value::from(r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionActionCollectionType"), &Value::from(php_array!["label" => "sylius.form.promotion.actions", "button_add_label" => "sylius.form.promotion.add_action"])])?.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber", &[])?])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_promotion".into())
}
