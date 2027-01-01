//! `CartChangesResetter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Resetter/CartChangesResetter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Resetter\CartChangesResetter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\OrderBundle\Resetter\CartChangesResetterInterface"])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private readonly EntityManagerInterface $manager")
        .method("__construct(EntityManagerInterface $manager)", constructor)
        .method("resetChanges(OrderInterface $cart): void", reset_changes)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("manager", args[0].clone())?;
    Ok(Value::Null)
}

/// `resetChanges()`.
fn reset_changes(this: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    if !this.get("manager")?.call("contains", &[cart])?.is_truthy() {
        return Ok(Value::Null);
    }
    let uow = this.get("manager")?.call("getUnitOfWork", &[])?;
    for (_, item) in cart.call("getItems", &[])?.pairs()? {
        for (_, unit) in item.call("getUnits", &[])?.pairs()? {
            if same(&uow.call("getEntityState", &[&unit])?, &Value::from(2)) {
                item.call("removeUnit", &[&unit])?;
            }
        }
        this.get("manager")?.call("refresh", &[&item])?;
    }
    this.get("manager")?.call("refresh", &[cart])?;
    Ok(Value::Null)
}
