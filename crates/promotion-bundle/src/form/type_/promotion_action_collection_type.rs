//! `PromotionActionCollectionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/PromotionActionCollectionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionActionCollectionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(
            r"Sylius\Bundle\PromotionBundle\Form\Type\Core\AbstractConfigurationCollectionType",
        )
        .import(&[r"Symfony\Component\OptionsResolver\OptionsResolver"])
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Sylius\Bundle\PromotionBundle\Form\Type\Core\AbstractConfigurationCollectionType",
        "configureOptions",
        &[resolver],
    )?;
    resolver.call(
        "setDefault",
        &[
            &Value::from("entry_type"),
            &Value::from(r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionActionType"),
        ],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_promotion_action_collection".into())
}
