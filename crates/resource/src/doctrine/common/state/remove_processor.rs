//! `RemoveProcessor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Doctrine/Common/State/RemoveProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Doctrine\Common\State\RemoveProcessor";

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
        return Ok(Value::Null);
    }
    match php::attempt(|| {
        manager.call("remove", &[data])?;
        manager.call("flush", &[])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Doctrine\DBAL\Exception\ForeignKeyConstraintViolationException"],
            ) =>
        {
            return Err(php::exception(
                r"Sylius\Resource\Exception\DeleteResourceException",
                &[],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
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
