//! `SimpleProductLockingListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/SimpleProductLockingListener.php

use orm_object::manager::OPTIMISTIC;
use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\SimpleProductLockingListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private EntityManagerInterface $manager")
        .method("__construct(EntityManagerInterface $manager)", constructor)
        .method("lock(GenericEvent $event): void", lock)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("manager", args[0].clone())?;
    Ok(Value::Null)
}

/// `lock()`.
fn lock(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &product,
        &Value::from(r"Sylius\Component\Core\Model\ProductInterface"),
    ])?;
    if product.call("isSimple", &[])?.is_truthy() {
        let product_variant = product.call("getVariants", &[])?.call("first", &[])?;
        this.get("manager")?.call(
            "lock",
            &[
                &product_variant,
                &Value::from(OPTIMISTIC),
                &product_variant.call("getVersion", &[])?,
            ],
        )?;
    }
    Ok(Value::Null)
}
