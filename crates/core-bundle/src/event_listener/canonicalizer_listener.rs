//! `CanonicalizerListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/CanonicalizerListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\CanonicalizerListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\Persistence\Event\LifecycleEventArgs",
            r"Sylius\Component\User\Canonicalizer\CanonicalizerInterface",
        ])
        .property("private CanonicalizerInterface $canonicalizer")
        .method(
            "__construct(CanonicalizerInterface $canonicalizer)",
            constructor,
        )
        .method(
            "canonicalize(LifecycleEventArgs $event): void",
            canonicalize,
        )
        .method("prePersist(LifecycleEventArgs $event): void", pre_persist)
        .method("preUpdate(LifecycleEventArgs $event): void", pre_update)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("canonicalizer", args[0].clone())?;
    Ok(Value::Null)
}

/// `canonicalize()`.
fn canonicalize(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let item = event.call("getObject", &[])?;
    if item.is_a(r"Sylius\Component\Core\Model\CustomerInterface") {
        item.call(
            "setEmailCanonical",
            &[&this
                .get("canonicalizer")?
                .call("canonicalize", &[&item.call("getEmail", &[])?])?],
        )?;
    } else if item.is_a(r"Sylius\Component\User\Model\UserInterface") {
        item.call(
            "setUsernameCanonical",
            &[&this
                .get("canonicalizer")?
                .call("canonicalize", &[&item.call("getUsername", &[])?])?],
        )?;
        item.call(
            "setEmailCanonical",
            &[&this
                .get("canonicalizer")?
                .call("canonicalize", &[&item.call("getEmail", &[])?])?],
        )?;
    }
    Ok(Value::Null)
}

/// `prePersist()`.
fn pre_persist(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.call("canonicalize", &[event])?;
    Ok(Value::Null)
}

/// `preUpdate()`.
fn pre_update(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.call("canonicalize", &[event])?;
    Ok(Value::Null)
}
