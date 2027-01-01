//! `PromotionActionFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Factory/PromotionActionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Factory\PromotionActionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Factory\PromotionActionFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionActionInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $decoratedFactory")
        .method(
            "__construct(FactoryInterface $decoratedFactory)",
            constructor,
        )
        .method("createNew(): PromotionActionInterface", create_new)
        .method(
            "createFixedDiscount(int $amount, string $channelCode): PromotionActionInterface",
            create_fixed_discount,
        )
        .method(
            "createUnitFixedDiscount(int $amount, string $channelCode): PromotionActionInterface",
            create_unit_fixed_discount,
        )
        .method(
            "createPercentageDiscount(float $percentage): PromotionActionInterface",
            create_percentage_discount,
        )
        .method(
            "createUnitPercentageDiscount(\
                 float $percentage, string $channelCode): PromotionActionInterface",
            create_unit_percentage_discount,
        )
        .method(
            "createShippingPercentageDiscount(float $percentage): PromotionActionInterface",
            create_shipping_percentage_discount,
        )
        .method(
            "private createAction(string $type, array $configuration): PromotionActionInterface",
            create_action,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedFactory", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("decoratedFactory")?.call("createNew", &[])
}

/// `createFixedDiscount()`.
fn create_fixed_discount(this: &Value, args: &[Value]) -> Outcome {
    let amount = &args[0];
    let channel_code = &args[1];
    this.call("createAction", &[&Value::from("order_fixed_discount"), &Value::from(php_array![php::key(channel_code)? => Value::from(php_array!["amount" => amount.clone()])])])
}

/// `createUnitFixedDiscount()`.
fn create_unit_fixed_discount(this: &Value, args: &[Value]) -> Outcome {
    let amount = &args[0];
    let channel_code = &args[1];
    this.call("createAction", &[&Value::from("unit_fixed_discount"), &Value::from(php_array![php::key(channel_code)? => Value::from(php_array!["amount" => amount.clone()])])])
}

/// `createPercentageDiscount()`.
fn create_percentage_discount(this: &Value, args: &[Value]) -> Outcome {
    let percentage = &args[0];
    this.call(
        "createAction",
        &[
            &Value::from("order_percentage_discount"),
            &Value::from(php_array!["percentage" => percentage.clone()]),
        ],
    )
}

/// `createUnitPercentageDiscount()`.
fn create_unit_percentage_discount(this: &Value, args: &[Value]) -> Outcome {
    let percentage = &args[0];
    let channel_code = &args[1];
    this.call("createAction", &[&Value::from("unit_percentage_discount"), &Value::from(php_array![php::key(channel_code)? => Value::from(php_array!["percentage" => percentage.clone()])])])
}

/// `createShippingPercentageDiscount()`.
fn create_shipping_percentage_discount(this: &Value, args: &[Value]) -> Outcome {
    let percentage = &args[0];
    this.call(
        "createAction",
        &[
            &Value::from("shipping_percentage_discount"),
            &Value::from(php_array!["percentage" => percentage.clone()]),
        ],
    )
}

/// `createAction()`.
fn create_action(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let configuration = &args[1];
    let action = this.call("createNew", &[])?;
    action.call("setType", &[type_])?;
    action.call("setConfiguration", &[configuration])?;
    Ok(action)
}
