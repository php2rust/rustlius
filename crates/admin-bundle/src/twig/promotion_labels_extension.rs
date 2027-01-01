//! `PromotionLabelsExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/PromotionLabelsExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\PromotionLabelsExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .property("private readonly array $ruleTypes")
        .property("private readonly array $actionTypes")
        .method(
            "__construct(array $ruleTypes, array $actionTypes)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .method(
            "getPromotionActionLabel(string $type): string",
            get_promotion_action_label,
        )
        .method(
            "getPromotionRuleLabel(string $type): string",
            get_promotion_rule_label,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("ruleTypes", args[0].clone())?;
    this.set("actionTypes", args[1].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_admin_get_promotion_action_label"),
                &Value::from(php_array![this.clone(), "getPromotionActionLabel"])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_admin_get_promotion_rule_label"),
                &Value::from(php_array![this.clone(), "getPromotionRuleLabel"])
            ]
        )?
    ]))
}

/// `getPromotionActionLabel()`.
fn get_promotion_action_label(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    Ok(match this.get("actionTypes")?.item(type_)? {
        Value::Null => "".into(),
        value => value,
    })
}

/// `getPromotionRuleLabel()`.
fn get_promotion_rule_label(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    Ok(match this.get("ruleTypes")?.item(type_)? {
        Value::Null => "".into(),
        value => value,
    })
}
