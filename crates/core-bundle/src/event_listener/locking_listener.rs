//! `LockingListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/LockingListener.php

use orm_object::manager::OPTIMISTIC;
use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\LockingListener";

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
    let subject = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &subject,
        &Value::from(r"Sylius\Resource\Model\VersionedInterface"),
    ])?;
    this.get("manager")?.call(
        "lock",
        &[
            &subject,
            &Value::from(OPTIMISTIC),
            &subject.call("getVersion", &[])?,
        ],
    )?;
    Ok(Value::Null)
}
