//! `PromotionCouponType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/PromotionCouponType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionCouponType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("usageLimit"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["label" => "sylius.form.promotion_coupon.usage_limit", "required" => false, "attr" => Value::from(php_array!["min" => 1])])])?.call("add", &[&Value::from("expiresAt"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateType"), &Value::from(php_array!["label" => "sylius.form.promotion_coupon.expires_at", "widget" => "single_text", "placeholder" => Value::from(php_array!["year" => "-", "month" => "-", "day" => "-"]), "required" => false])])?.call("add", &[&Value::from("trackUsage"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.promotion_coupon.track_usage", "help" => "sylius.form.promotion_coupon.track_usage_details", "required" => false])])?.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber", &[])?])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_promotion_coupon".into())
}
