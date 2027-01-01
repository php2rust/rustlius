//! `ProductInPromotionRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/ProductInPromotionRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Checker\ProductInPromotionRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Promotion\Checker\ProductInPromotionRuleCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private RepositoryInterface $promotionRuleRepository")
        .method(
            "__construct(RepositoryInterface $promotionRuleRepository)",
            constructor,
        )
        .method("isInUse(ProductInterface $product): bool", is_in_use)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionRuleRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `isInUse()`.
fn is_in_use(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let promotion_rules = this.get("promotionRuleRepository")?.call(
        "findBy",
        &[&Value::from(php_array!["type" => "contains_product"])],
    )?;
    for (_, promotion_rule) in promotion_rules.pairs()? {
        let configuration = promotion_rule.call("getConfiguration", &[])?;
        if same(
            &product.call("getCode", &[])?,
            &configuration.item(&Value::from("product_code"))?,
        ) {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
