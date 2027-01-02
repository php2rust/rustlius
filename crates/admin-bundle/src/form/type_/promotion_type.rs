//! `PromotionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/PromotionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\PromotionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("getParent(): string", get_parent)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addEventListener", &[&Value::from("form.post_set_data"), &php::closure(move |args| { let event = &args[0];
let promotion = event.call("getData", &[])?;
if promotion.is_a(r"Sylius\Component\Promotion\Model\PromotionInterface") && !promotion.call("isTrackUsage", &[])?.is_truthy() {
event.call("getForm", &[])?.call("add", &[&Value::from("usageLimit"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["label" => "sylius.form.promotion.usage_limit", "required" => false, "disabled" => true, "attr" => Value::from(php_array!["min" => 1])])])?;
}
Ok(Value::Null) })])?;
    builder.call("addEventListener", &[&Value::from("form.pre_submit"), &php::closure(move |args| { let event = &args[0];
let data = event.call("getData", &[])?;
let track_usage = Value::from(data.has_item(&Value::from("trackUsage"))? && data.item(&Value::from("trackUsage"))?.is_truthy());
event.call("getForm", &[])?.call("add", &[&Value::from("usageLimit"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["label" => "sylius.form.promotion.usage_limit", "required" => false, "disabled" => !track_usage.is_truthy(), "attr" => Value::from(php_array!["min" => 1])])])?;
Ok(Value::Null) })])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_promotion".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionType".into())
}
