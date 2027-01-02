//! `ItemTotalConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/Rule/ItemTotalConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Form\Type\Rule\ItemTotalConfigurationType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Component\Promotion\Checker\Comparison\ComparisonOperatorMatcherInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private ?ComparisonOperatorMatcherInterface $comparisonOperatorMatcher")
        .method(
            "__construct(?ComparisonOperatorMatcherInterface $comparisonOperatorMatcher = null)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method(
            "private buildTranslatedChoices(string $translationKeyPrefix): array",
            build_translated_choices,
        )
        .method(
            "private getComparisonOperatorMatcher(): ComparisonOperatorMatcherInterface",
            get_comparison_operator_matcher,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("comparisonOperatorMatcher", args[0].clone())?;
    if this.get("comparisonOperatorMatcher")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/promotion-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "Not passing a \"%s\" to \"%s\" is deprecated and will be required in Sylius \
                 3.0.",
            ),
            &Value::from(
                r"Sylius\Component\Promotion\Checker\Comparison\ComparisonOperatorMatcherInterface",
            ),
            &Value::from(
                r"Sylius\Bundle\PromotionBundle\Form\Type\Rule\ItemTotalConfigurationType",
            ),
        ])?;
    }
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    builder.call("add", &[&Value::from("amount"), &Value::from(r"Sylius\Bundle\MoneyBundle\Form\Type\MoneyType"), &Value::from(php_array!["label" => "sylius.form.promotion_rule.item_total_configuration.amount", "currency" => options.item(&Value::from("currency"))?])])?.call("add", &[&Value::from("comparison_operator"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"), &Value::from(php_array!["label" => "sylius.form.promotion_rule.item_total_configuration.comparison_operator.label", "choices" => this.call("buildTranslatedChoices", &[&Value::from("sylius.form.promotion_rule.item_total_configuration.comparison_operator.choices.")])?])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call("setRequired", &[&Value::from("currency")])?
        .call(
            "setAllowedTypes",
            &[&Value::from("currency"), &Value::from("string")],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_promotion_rule_item_total_configuration".into())
}

/// `buildTranslatedChoices()`.
fn build_translated_choices(this: &Value, args: &[Value]) -> Outcome {
    let translation_key_prefix = &args[0];
    let mut choices = Value::from(PhpArray::new());
    for (name, operator) in this
        .call("getComparisonOperatorMatcher", &[])?
        .call("getAvailableComparisonOperators", &[])?
        .pairs()?
    {
        php::assign(
            &mut choices,
            &[Some(php::concat(&[translation_key_prefix, &name])?)],
            operator.clone(),
        )?;
    }
    Ok(choices)
}

/// `getComparisonOperatorMatcher()`.
fn get_comparison_operator_matcher(this: &Value, _: &[Value]) -> Outcome {
    Ok({
        if this.get("comparisonOperatorMatcher")?.is_null() {
            this.set(
                "comparisonOperatorMatcher",
                construct(
                    r"Sylius\Component\Promotion\Checker\Comparison\ComparisonOperatorMatcher",
                    &[],
                )?,
            )?;
        }
        this.get("comparisonOperatorMatcher")?
    })
}
