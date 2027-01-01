//! `PerChannelPromotionActionCommand`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Action/PerChannelPromotionActionCommand.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Action\PerChannelPromotionActionCommand";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Promotion\Action\PromotionActionCommandInterface"])
        .import(&[
            r"Sylius\Component\Promotion\Action\PromotionActionCommandInterface",
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
        ])
        .property("private PromotionActionCommandInterface $promotionActionCommand")
        .method(
            "__construct(PromotionActionCommandInterface $promotionActionCommand)",
            constructor,
        )
        .method(
            "execute(\
                 PromotionSubjectInterface $subject, array $configuration, PromotionInterface \
                 $promotion): bool",
            execute,
        )
        .method(
            "revert(\
                 PromotionSubjectInterface $subject, array $configuration, PromotionInterface \
                 $promotion): void",
            revert,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionActionCommand", args[0].clone())?;
    Ok(Value::Null)
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    let promotion = &args[2];
    if !subject.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Err(resource::exception::unexpected_type(&[
            subject,
            &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
        ])?);
    }
    let channel = subject.call("getChannel", &[])?;
    if channel.is_null() {
        return Ok(Value::from(false));
    }
    let channel_code = channel.call("getCode", &[])?;
    if !configuration.has_item(&channel_code)?
        || !php::is_array(&[&configuration.item(&channel_code)?])?.is_truthy()
    {
        return Ok(Value::from(false));
    }
    this.get("promotionActionCommand")?.call(
        "execute",
        &[subject, &configuration.item(&channel_code)?, promotion],
    )
}

/// `revert()`.
fn revert(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    let promotion = &args[2];
    if !subject.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Err(resource::exception::unexpected_type(&[
            subject,
            &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
        ])?);
    }
    let channel = subject.call("getChannel", &[])?;
    if channel.is_null() {
        return Ok(Value::Null);
    }
    let channel_code = channel.call("getCode", &[])?;
    if !configuration.has_item(&channel_code)?
        || !php::is_array(&[&configuration.item(&channel_code)?])?.is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("promotionActionCommand")?.call(
        "revert",
        &[subject, &configuration.item(&channel_code)?, promotion],
    )?;
    Ok(Value::Null)
}
