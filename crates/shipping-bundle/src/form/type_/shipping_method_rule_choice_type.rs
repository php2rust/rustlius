//! `ShippingMethodRuleChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/ShippingMethodRuleChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodRuleChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\OptionsResolver\OptionsResolver"])
        .property("private array $rules")
        .method("__construct(array $rules)", constructor)
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("rules", args[0].clone())?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => php::array_flip(&[&this.get("rules")?])?, "placeholder" => "sylius.form.shipping_method_rule.select"])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shipping_method_rule_choice".into())
}
