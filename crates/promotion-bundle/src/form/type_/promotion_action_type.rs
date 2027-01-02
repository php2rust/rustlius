//! `PromotionActionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/PromotionActionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionActionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(
            r"Sylius\Bundle\PromotionBundle\Form\Type\AbstractConfigurablePromotionElementType",
        )
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options = []): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call_of(
        r"Sylius\Bundle\PromotionBundle\Form\Type\AbstractConfigurablePromotionElementType",
        "buildForm",
        &[builder, options],
    )?;
    builder.call("add", &[&Value::from("type"), &Value::from(r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionActionChoiceType"), &Value::from(php_array!["label" => "sylius.form.promotion_action.type", "attr" => Value::from(php_array!["data-form-collection" => "update"])])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_promotion_action".into())
}
