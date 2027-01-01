//! `AtomicOrderPromotionsUsageModifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Promotion/Modifier/AtomicOrderPromotionsUsageModifier.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Doctrine\ORM\Promotion\Modifier\AtomicOrderPromotionsUsageModifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Promotion\Modifier\OrderPromotionsUsageModifierInterface",
        ])
        .import(&[
            r"Doctrine\DBAL\Connection",
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\PromotionCouponInterface",
            r"Sylius\Component\Core\Promotion\Modifier\OrderPromotionsUsageModifierInterface",
            r"Sylius\Component\Promotion\Model\PromotionInterface",
        ])
        .property("private readonly ?Connection $connection")
        .property("private readonly OrderPromotionsUsageModifierInterface $decoratedModifier")
        .property("private readonly EntityManagerInterface $entityManager")
        .method(
            "__construct(\
                 ?Connection $connection, OrderPromotionsUsageModifierInterface \
                 $decoratedModifier, EntityManagerInterface $entityManager)",
            constructor,
        )
        .method("increment(OrderInterface $order): void", increment)
        .method("decrement(OrderInterface $order): void", decrement)
        .method(
            "private incrementPromotionUsage(PromotionInterface $promotion): void",
            increment_promotion_usage,
        )
        .method(
            "private decrementPromotionUsage(PromotionInterface $promotion): void",
            decrement_promotion_usage,
        )
        .method(
            "private incrementCouponUsage(\
                 PromotionCouponInterface $coupon, OrderInterface $order): void",
            increment_coupon_usage,
        )
        .method(
            "private assertPerCustomerCouponUsageLimitNotReached(\
                 PromotionCouponInterface $coupon, OrderInterface $order, int \
                 $perCustomerUsageLimit): void",
            assert_per_customer_coupon_usage_limit_not_reached,
        )
        .method(
            "private decrementCouponUsage(PromotionCouponInterface $coupon): void",
            decrement_coupon_usage,
        )
        .method("private getConnection(): Connection", get_connection)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("connection", args[0].clone())?;
    this.set("decoratedModifier", args[1].clone())?;
    this.set("entityManager", args[2].clone())?;
    if !this.get("connection")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/core-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "Passing a \"%s\" as the first constructor argument is deprecated and will be \
                 prohibited in Sylius 3.0.",
            ),
            &Value::from(r"Doctrine\DBAL\Connection"),
        ])?;
    }
    Ok(Value::Null)
}

/// `increment()`.
fn increment(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, promotion) in order.call("getPromotions", &[])?.pairs()? {
        if !promotion.call("isTrackUsage", &[])?.is_truthy() {
            continue;
        }
        this.call("incrementPromotionUsage", &[&promotion])?;
    }
    let coupon = order.call("getPromotionCoupon", &[])?;
    if coupon.is_null() || !coupon.call("isTrackUsage", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    this.call("incrementCouponUsage", &[&coupon, order])?;
    Ok(Value::Null)
}

/// `decrement()`.
fn decrement(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, promotion) in order.call("getPromotions", &[])?.pairs()? {
        if !promotion.call("isTrackUsage", &[])?.is_truthy() {
            continue;
        }
        this.call("decrementPromotionUsage", &[&promotion])?;
    }
    let coupon = order.call("getPromotionCoupon", &[])?;
    if coupon.is_null() || !coupon.call("isTrackUsage", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    if same(&Value::from("cancelled"), &order.call("getState", &[])?)
        && !coupon
            .call("isReusableFromCancelledOrders", &[])?
            .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.call("decrementCouponUsage", &[&coupon])?;
    Ok(Value::Null)
}

/// `incrementPromotionUsage()`.
fn increment_promotion_usage(this: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[0];
    let affected = this.call("getConnection", &[])?.call(
        "executeStatement",
        &[
            &Value::from(
                "UPDATE sylius_promotion\n             SET used = used + 1\n             WHERE \
                 id = :id AND (usage_limit IS NULL OR used < usage_limit)",
            ),
            &Value::from(php_array!["id" => promotion.call("getId", &[])?]),
        ],
    )?;
    if same(&Value::from(0), &affected) {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Core\Promotion\Exception\PromotionUsageLimitReachedException",
            "withPromotionCode",
            &[&php::strval(&promotion.call("getCode", &[])?)?],
        )?));
    }
    this.get("entityManager")?.call("refresh", &[promotion])?;
    Ok(Value::Null)
}

/// `decrementPromotionUsage()`.
fn decrement_promotion_usage(this: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[0];
    this.call("getConnection", &[])?.call(
        "executeStatement",
        &[
            &Value::from("UPDATE sylius_promotion SET used = GREATEST(used - 1, 0) WHERE id = :id"),
            &Value::from(php_array!["id" => promotion.call("getId", &[])?]),
        ],
    )?;
    this.get("entityManager")?.call("refresh", &[promotion])?;
    Ok(Value::Null)
}

/// `incrementCouponUsage()`.
fn increment_coupon_usage(this: &Value, args: &[Value]) -> Outcome {
    let coupon = &args[0];
    let order = &args[1];
    let row = this.call("getConnection", &[])?.call(
        "fetchAssociative",
        &[
            &Value::from(
                "SELECT used, usage_limit, per_customer_usage_limit FROM \
                 sylius_promotion_coupon WHERE id = :id FOR UPDATE",
            ),
            &Value::from(php_array!["id" => coupon.call("getId", &[])?]),
        ],
    )?;
    if same(&Value::from(false), &row) {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Core\Promotion\Exception\PromotionUsageLimitReachedException",
            "withCouponCode",
            &[&php::strval(&coupon.call("getCode", &[])?)?],
        )?));
    }
    if !row.item(&Value::from("usage_limit"))?.is_null()
        && !ops::less(
            &php::intval(&row.item(&Value::from("used"))?),
            &php::intval(&row.item(&Value::from("usage_limit"))?),
        )
    {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Core\Promotion\Exception\PromotionUsageLimitReachedException",
            "withCouponCode",
            &[&php::strval(&coupon.call("getCode", &[])?)?],
        )?));
    }
    if !row
        .item(&Value::from("per_customer_usage_limit"))?
        .is_null()
    {
        this.call(
            "assertPerCustomerCouponUsageLimitNotReached",
            &[
                coupon,
                order,
                &php::intval(&row.item(&Value::from("per_customer_usage_limit"))?),
            ],
        )?;
    }
    this.call("getConnection", &[])?.call(
        "executeStatement",
        &[
            &Value::from("UPDATE sylius_promotion_coupon SET used = used + 1 WHERE id = :id"),
            &Value::from(php_array!["id" => coupon.call("getId", &[])?]),
        ],
    )?;
    this.get("entityManager")?.call("refresh", &[coupon])?;
    Ok(Value::Null)
}

/// `assertPerCustomerCouponUsageLimitNotReached()`.
fn assert_per_customer_coupon_usage_limit_not_reached(this: &Value, args: &[Value]) -> Outcome {
    let coupon = &args[0];
    let order = &args[1];
    let per_customer_usage_limit = &args[2];
    let customer = order.call("getCustomer", &[])?;
    if customer.is_null() || customer.call("getId", &[])?.is_null() {
        return Ok(Value::Null);
    }
    let mut sql = "SELECT o.id FROM sylius_order o\n                WHERE o.customer_id = \
                 :customerId\n                AND o.promotion_coupon_id = :couponId\n           \
                      AND o.state != :stateCart"
        .into();
    let mut params = Value::from(
        php_array!["customerId" => customer.call("getId", &[])?, "couponId" => coupon.call("getId", &[])?, "stateCart" => "cart"],
    );
    let mut types = Value::from(PhpArray::new());
    if coupon
        .call("isReusableFromCancelledOrders", &[])?
        .is_truthy()
    {
        sql = php::concat(&[&sql, &Value::from(" AND o.state != :stateCancelled")])?;
        php::assign(
            &mut params,
            &[Some("stateCancelled".into())],
            "cancelled".into(),
        )?;
    }
    let track_usage_since = coupon.call("getTrackUsageSince", &[])?;
    if !track_usage_since.is_null() {
        sql = php::concat(&[&sql, &Value::from(" AND o.checkout_completed_at >= :since")])?;
        php::assign(
            &mut params,
            &[Some("since".into())],
            track_usage_since.clone(),
        )?;
        php::assign(
            &mut types,
            &[Some("since".into())],
            "datetime_immutable".into(),
        )?;
    }
    sql = php::concat(&[&sql, &Value::from(" FOR UPDATE")])?;
    let count = php::count(&[&this
        .call("getConnection", &[])?
        .call("fetchAllAssociative", &[&sql, &params, &types])?])?;
    if !ops::less(&count, per_customer_usage_limit) {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Core\Promotion\Exception\PromotionUsageLimitReachedException",
            "withCouponCode",
            &[&php::strval(&coupon.call("getCode", &[])?)?],
        )?));
    }
    Ok(Value::Null)
}

/// `decrementCouponUsage()`.
fn decrement_coupon_usage(this: &Value, args: &[Value]) -> Outcome {
    let coupon = &args[0];
    this.call("getConnection", &[])?.call(
        "executeStatement",
        &[
            &Value::from(
                "UPDATE sylius_promotion_coupon SET used = GREATEST(used - 1, 0) WHERE id = \
                 :id",
            ),
            &Value::from(php_array!["id" => coupon.call("getId", &[])?]),
        ],
    )?;
    this.get("entityManager")?.call("refresh", &[coupon])?;
    Ok(Value::Null)
}

/// `getConnection()`.
fn get_connection(this: &Value, _: &[Value]) -> Outcome {
    this.get("entityManager")?.call("getConnection", &[])
}
