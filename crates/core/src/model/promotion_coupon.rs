//! `PromotionCoupon`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/PromotionCoupon.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\PromotionCoupon";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Promotion\Model\PromotionCoupon")
        .implements(&[
            r"Sylius\Component\Core\Model\PromotionCouponInterface",
            r"Sylius\Resource\Model\VersionedInterface",
        ])
        .property("protected $version = 1")
        .property("protected $perCustomerUsageLimit")
        .property("protected $reusableFromCancelledOrders = true")
        .getter("getPerCustomerUsageLimit(): ?int", "perCustomerUsageLimit")
        .setter(
            "setPerCustomerUsageLimit(?int $perCustomerUsageLimit): void",
            "perCustomerUsageLimit",
        )
        .getter(
            "isReusableFromCancelledOrders(): bool",
            "reusableFromCancelledOrders",
        )
        .setter(
            "setReusableFromCancelledOrders(bool $reusableFromCancelledOrders): void",
            "reusableFromCancelledOrders",
        )
        .method("getVersion(): ?int", get_version)
        .method("setVersion(?int $version): void", set_version)
        .register();
}

/// `getVersion()`.
fn get_version(this: &Value, _: &[Value]) -> Outcome {
    php::trigger_deprecation(&[
        &Value::from("sylius/core"),
        &Value::from("2.3"),
        &Value::from(
            "The \"%s()\" method is deprecated since Sylius 2.3 and will be removed in \
                 Sylius 3.0.",
        ),
        &Value::from(r"Sylius\Component\Core\Model\PromotionCoupon::getVersion"),
    ])?;
    this.get("version")
}

/// `setVersion()`.
fn set_version(this: &Value, args: &[Value]) -> Outcome {
    let version = &args[0];
    php::trigger_deprecation(&[
        &Value::from("sylius/core"),
        &Value::from("2.3"),
        &Value::from(
            "The \"%s()\" method is deprecated since Sylius 2.3 and will be removed in \
                 Sylius 3.0.",
        ),
        &Value::from(r"Sylius\Component\Core\Model\PromotionCoupon::setVersion"),
    ])?;
    this.set("version", version.clone())?;
    Ok(Value::Null)
}
