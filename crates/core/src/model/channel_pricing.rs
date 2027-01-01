//! `ChannelPricing`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ChannelPricing.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ChannelPricing";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Model\ChannelPricingInterface",
            "Stringable",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $id")
        .property("protected $channelCode")
        .property("protected $productVariant")
        .property("protected $price")
        .property("protected $originalPrice")
        .property("protected $minimumPrice = 0")
        .property("protected $lowestPriceBeforeDiscount")
        .property("protected $appliedPromotions")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getChannelCode(): ?string", "channelCode")
        .setter("setChannelCode(?string $channelCode): void", "channelCode")
        .getter(
            "getProductVariant(): ?ProductVariantInterface",
            "productVariant",
        )
        .setter(
            "setProductVariant(?ProductVariantInterface $productVariant): void",
            "productVariant",
        )
        .getter("getPrice(): ?int", "price")
        .setter("setPrice(?int $price): void", "price")
        .getter("getOriginalPrice(): ?int", "originalPrice")
        .setter(
            "setOriginalPrice(?int $originalPrice): void",
            "originalPrice",
        )
        .getter(
            "getLowestPriceBeforeDiscount(): ?int",
            "lowestPriceBeforeDiscount",
        )
        .setter(
            "setLowestPriceBeforeDiscount(?int $lowestPriceBeforeDiscount): void",
            "lowestPriceBeforeDiscount",
        )
        .method("isPriceReduced(): bool", is_price_reduced)
        .getter("getMinimumPrice(): int", "minimumPrice")
        .method(
            "setMinimumPrice(?int $minimumPrice): void",
            set_minimum_price,
        )
        .getter("getAppliedPromotions(): Collection", "appliedPromotions")
        .method(
            "addAppliedPromotion(CatalogPromotionInterface $catalogPromotion): void",
            add_applied_promotion,
        )
        .method(
            "removeAppliedPromotion(CatalogPromotionInterface $catalogPromotion): void",
            remove_applied_promotion,
        )
        .contains(
            "hasPromotionApplied(CatalogPromotionInterface $catalogPromotion): bool",
            "appliedPromotions",
        )
        .method("clearAppliedPromotions(): void", clear_applied_promotions)
        .method(
            "hasExclusiveCatalogPromotionApplied(): bool",
            has_exclusive_catalog_promotion_applied,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("appliedPromotions", collection::empty())?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getPrice", &[])?)
}

/// `isPriceReduced()`.
fn is_price_reduced(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(ops::less(
        &this.get("price")?,
        &this.get("originalPrice")?,
    )))
}

/// `setMinimumPrice()`.
fn set_minimum_price(this: &Value, args: &[Value]) -> Outcome {
    let minimum_price = &args[0];
    this.set(
        "minimumPrice",
        match minimum_price.clone() {
            value if value.is_truthy() => value,
            _ => Value::from(0),
        },
    )?;
    Ok(Value::Null)
}

/// `addAppliedPromotion()`.
fn add_applied_promotion(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    if this
        .get("appliedPromotions")?
        .call("contains", &[catalog_promotion])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("appliedPromotions")?
        .call("add", &[catalog_promotion])?;
    Ok(Value::Null)
}

/// `removeAppliedPromotion()`.
fn remove_applied_promotion(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    this.get("appliedPromotions")?
        .call("removeElement", &[catalog_promotion])?;
    Ok(Value::Null)
}

/// `clearAppliedPromotions()`.
fn clear_applied_promotions(this: &Value, _: &[Value]) -> Outcome {
    this.get("appliedPromotions")?.call("clear", &[])?;
    Ok(Value::Null)
}

/// `hasExclusiveCatalogPromotionApplied()`.
fn has_exclusive_catalog_promotion_applied(this: &Value, _: &[Value]) -> Outcome {
    for (_, applied_promotion) in this.get("appliedPromotions")?.pairs()? {
        if applied_promotion.call("isExclusive", &[])?.is_truthy() {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
