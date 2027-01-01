//! `PromotionRuleFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Factory/PromotionRuleFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Factory\PromotionRuleFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Factory\PromotionRuleFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionRuleInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $decoratedFactory")
        .method(
            "__construct(FactoryInterface $decoratedFactory)",
            constructor,
        )
        .method("createNew(): PromotionRuleInterface", create_new)
        .method(
            "createCartQuantity(\
                 int $count, string $comparisonOperator = '>='): PromotionRuleInterface",
            create_cart_quantity,
        )
        .method(
            "createItemTotal(\
                 string $channelCode, int $amount, string $comparisonOperator = '>='): \
                 PromotionRuleInterface",
            create_item_total,
        )
        .method(
            "createHasTaxon(array $taxons): PromotionRuleInterface",
            create_has_taxon,
        )
        .method(
            "createItemsFromTaxonTotal(\
                 string $channelCode, string $taxonCode, int $amount): PromotionRuleInterface",
            create_items_from_taxon_total,
        )
        .method(
            "createNthOrder(int $nth): PromotionRuleInterface",
            create_nth_order,
        )
        .method(
            "createContainsProduct(string $productCode): PromotionRuleInterface",
            create_contains_product,
        )
        .method(
            "private createPromotionRule(\
                 string $type, array $configuration): PromotionRuleInterface",
            create_promotion_rule,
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

/// `createCartQuantity()`.
fn create_cart_quantity(this: &Value, args: &[Value]) -> Outcome {
    let count = &args[0];
    let comparison_operator = &args[1];
    this.call("createPromotionRule", &[&Value::from("cart_quantity"), &Value::from(php_array!["count" => count.clone(), "comparison_operator" => comparison_operator.clone()])])
}

/// `createItemTotal()`.
fn create_item_total(this: &Value, args: &[Value]) -> Outcome {
    let channel_code = &args[0];
    let amount = &args[1];
    let comparison_operator = &args[2];
    this.call("createPromotionRule", &[&Value::from("item_total"), &Value::from(php_array![php::key(channel_code)? => Value::from(php_array!["amount" => amount.clone(), "comparison_operator" => comparison_operator.clone()])])])
}

/// `createHasTaxon()`.
fn create_has_taxon(this: &Value, args: &[Value]) -> Outcome {
    let taxons = &args[0];
    this.call(
        "createPromotionRule",
        &[
            &Value::from("has_taxon"),
            &Value::from(php_array!["taxons" => taxons.clone()]),
        ],
    )
}

/// `createItemsFromTaxonTotal()`.
fn create_items_from_taxon_total(this: &Value, args: &[Value]) -> Outcome {
    let channel_code = &args[0];
    let taxon_code = &args[1];
    let amount = &args[2];
    this.call("createPromotionRule", &[&Value::from("total_of_items_from_taxon"), &Value::from(php_array![php::key(channel_code)? => Value::from(php_array!["taxon" => taxon_code.clone(), "amount" => amount.clone()])])])
}

/// `createNthOrder()`.
fn create_nth_order(this: &Value, args: &[Value]) -> Outcome {
    let nth = &args[0];
    this.call(
        "createPromotionRule",
        &[
            &Value::from("nth_order"),
            &Value::from(php_array!["nth" => nth.clone()]),
        ],
    )
}

/// `createContainsProduct()`.
fn create_contains_product(this: &Value, args: &[Value]) -> Outcome {
    let product_code = &args[0];
    this.call(
        "createPromotionRule",
        &[
            &Value::from("contains_product"),
            &Value::from(php_array!["product_code" => product_code.clone()]),
        ],
    )
}

/// `createPromotionRule()`.
fn create_promotion_rule(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let configuration = &args[1];
    let rule = this.call("createNew", &[])?;
    rule.call("setType", &[type_])?;
    rule.call("setConfiguration", &[configuration])?;
    Ok(rule)
}
