//! `OrderInventoryOperator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Inventory/Operator/OrderInventoryOperator.php

use orm_object::manager::OPTIMISTIC;
use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Doctrine\ORM\Inventory\Operator\OrderInventoryOperator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Inventory\Operator\OrderInventoryOperatorInterface"])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Component\Core\Inventory\Operator\OrderInventoryOperatorInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
        ])
        .property("private OrderInventoryOperatorInterface $decoratedOperator")
        .property("private EntityManagerInterface $productVariantManager")
        .method(
            "__construct(\
                 OrderInventoryOperatorInterface $decoratedOperator, EntityManagerInterface \
                 $productVariantManager)",
            constructor,
        )
        .method("cancel(OrderInterface $order): void", cancel)
        .method("hold(OrderInterface $order): void", hold)
        .method("sell(OrderInterface $order): void", sell)
        .method(
            "private lockProductVariants(OrderInterface $order): void",
            lock_product_variants,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedOperator", args[0].clone())?;
    this.set("productVariantManager", args[1].clone())?;
    Ok(Value::Null)
}

/// `cancel()`.
fn cancel(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    this.call("lockProductVariants", &[order])?;
    this.get("decoratedOperator")?.call("cancel", &[order])?;
    Ok(Value::Null)
}

/// `hold()`.
fn hold(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    this.call("lockProductVariants", &[order])?;
    this.get("decoratedOperator")?.call("hold", &[order])?;
    Ok(Value::Null)
}

/// `sell()`.
fn sell(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    this.call("lockProductVariants", &[order])?;
    this.get("decoratedOperator")?.call("sell", &[order])?;
    Ok(Value::Null)
}

/// `lockProductVariants()`.
fn lock_product_variants(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, order_item) in order.call("getItems", &[])?.pairs()? {
        let variant = order_item.call("getVariant", &[])?;
        if !variant.call("isTracked", &[])?.is_truthy() {
            continue;
        }
        this.get("productVariantManager")?.call(
            "lock",
            &[
                &variant,
                &Value::from(OPTIMISTIC),
                &variant.call("getVersion", &[])?,
            ],
        )?;
    }
    Ok(Value::Null)
}
