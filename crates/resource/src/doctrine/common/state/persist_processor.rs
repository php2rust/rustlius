//! `PersistProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Doctrine/Common/State/PersistProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Doctrine\Common\State\PersistProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProcessorInterface"])
        .uses(crate::reflection::class_info::class_info)
        .import(&[
            r"Doctrine\Persistence\ManagerRegistry",
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
        ])
        .property("private ManagerRegistry $managerRegistry")
        .method("__construct(ManagerRegistry $managerRegistry)", constructor)
        .method(
            "process(mixed $data, Operation $operation, Context $context): mixed",
            process,
        )
        .method(
            "private getManager(object $data): ?ObjectManager",
            get_manager,
        )
        .method(
            "private isDeferredExplicit(ObjectManager $manager, object $data): bool",
            is_deferred_explicit,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("managerRegistry", args[0].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let manager;
    if !php::is_object(&[data])?.is_truthy()
        || !({
            manager = this.call("getManager", &[data])?;
            manager.clone()
        })
        .is_truthy()
    {
        return Ok(data.clone());
    }
    if !manager.call("contains", &[data])?.is_truthy()
        || this
            .call("isDeferredExplicit", &[&manager, data])?
            .is_truthy()
    {
        manager.call("persist", &[data])?;
    }
    manager.call("flush", &[])?;
    manager.call("refresh", &[data])?;
    Ok(data.clone())
}

/// `getManager()`.
fn get_manager(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    this.get("managerRegistry")?.call(
        "getManagerForClass",
        &[&this.call("getObjectClass", &[data])?],
    )
}

/// `isDeferredExplicit()`.
fn is_deferred_explicit(this: &Value, args: &[Value]) -> Outcome {
    let manager = &args[0];
    let data = &args[1];
    let class_metadata = manager.call(
        "getClassMetadata",
        &[&this.call("getObjectClass", &[data])?],
    )?;
    if class_metadata.is_a(r"Doctrine\ORM\Mapping\ClassMetadata")
        && php::method_exists(&[
            &class_metadata,
            &Value::from("isChangeTrackingDeferredExplicit"),
        ])?
        .is_truthy()
    {
        return class_metadata.call("isChangeTrackingDeferredExplicit", &[]);
    }
    Ok(Value::from(false))
}
