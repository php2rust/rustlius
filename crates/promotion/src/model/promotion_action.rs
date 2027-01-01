//! `PromotionAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Model/PromotionAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Model\PromotionAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Model\PromotionActionInterface",
            r"Sylius\Component\Promotion\Model\ConfigurablePromotionElementInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $type")
        .property("protected $configuration = []")
        .property("protected $promotion")
        .getter("getId()", "id")
        .getter("getType(): ?string", "type")
        .method("setType(?string $type): void", set_type)
        .getter("getConfiguration(): array", "configuration")
        .setter(
            "setConfiguration(array $configuration): void",
            "configuration",
        )
        .getter("getPromotion(): ?PromotionInterface", "promotion")
        .setter(
            "setPromotion(?PromotionInterface $promotion): void",
            "promotion",
        )
        .register();
}

/// `setType()`.
fn set_type(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    if !same(&this.get("type")?, type_) {
        this.set("configuration", Value::from(PhpArray::new()))?;
    }
    this.set("type", type_.clone())?;
    Ok(Value::Null)
}
