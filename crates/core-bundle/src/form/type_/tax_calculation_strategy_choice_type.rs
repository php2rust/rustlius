//! `TaxCalculationStrategyChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/TaxCalculationStrategyChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\TaxCalculationStrategyChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\OptionsResolver\OptionsResolver"])
        .property("private array $strategies")
        .method("__construct(array $strategies)", constructor)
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
    this.set("strategies", args[0].clone())?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(
            php_array!["choices" => php::array_flip(&[&this.get("strategies")?])?],
        )],
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_tax_calculation_strategy_choice".into())
}
