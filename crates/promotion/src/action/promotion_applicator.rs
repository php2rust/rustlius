//! `PromotionApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Action/PromotionApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Action\PromotionApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Action\PromotionApplicatorInterface"])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
            r"Sylius\Component\Registry\ServiceRegistryInterface",
        ])
        .property("private ServiceRegistryInterface $registry")
        .method(
            "__construct(ServiceRegistryInterface $registry)",
            constructor,
        )
        .method(
            "apply(PromotionSubjectInterface $subject, PromotionInterface $promotion): void",
            apply,
        )
        .method(
            "revert(PromotionSubjectInterface $subject, PromotionInterface $promotion): void",
            revert,
        )
        .method(
            "private getActionCommandByType(string $type): PromotionActionCommandInterface",
            get_action_command_by_type,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("registry", args[0].clone())?;
    Ok(Value::Null)
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let promotion = &args[1];
    let mut apply_promotion = Value::from(false);
    for (_, action) in promotion.call("getActions", &[])?.pairs()? {
        let result = this
            .call("getActionCommandByType", &[&action.call("getType", &[])?])?
            .call(
                "execute",
                &[subject, &action.call("getConfiguration", &[])?, promotion],
            )?;
        apply_promotion = Value::from(apply_promotion.is_truthy() || result.is_truthy());
    }
    if apply_promotion.is_truthy() {
        subject.call("addPromotion", &[promotion])?;
    }
    Ok(Value::Null)
}

/// `revert()`.
fn revert(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let promotion = &args[1];
    for (_, action) in promotion.call("getActions", &[])?.pairs()? {
        this.call("getActionCommandByType", &[&action.call("getType", &[])?])?
            .call(
                "revert",
                &[subject, &action.call("getConfiguration", &[])?, promotion],
            )?;
    }
    subject.call("removePromotion", &[promotion])?;
    Ok(Value::Null)
}

/// `getActionCommandByType()`.
fn get_action_command_by_type(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    this.get("registry")?.call("get", &[type_])
}
