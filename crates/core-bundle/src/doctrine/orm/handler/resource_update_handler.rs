//! `ResourceUpdateHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Handler/ResourceUpdateHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\Handler\ResourceUpdateHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\ResourceUpdateHandlerInterface"])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Bundle\ResourceBundle\Controller\RequestConfiguration",
            r"Sylius\Bundle\ResourceBundle\Controller\ResourceUpdateHandlerInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("private ResourceUpdateHandlerInterface $decoratedHandler")
        .property("private EntityManagerInterface $entityManager")
        .method(
            "__construct(\
                 ResourceUpdateHandlerInterface $decoratedHandler, EntityManagerInterface \
                 $entityManager)",
            constructor,
        )
        .method(
            "handle(\
                 ResourceInterface $resource, RequestConfiguration $requestConfiguration, \
                 ObjectManager $manager): void",
            handle,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedHandler", args[0].clone())?;
    this.set("entityManager", args[1].clone())?;
    Ok(Value::Null)
}

/// `handle()`.
fn handle(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let request_configuration = &args[1];
    let manager = &args[2];
    this.get("entityManager")?.call("beginTransaction", &[])?;
    match php::attempt(|| {
        this.get("decoratedHandler")?
            .call("handle", &[resource, request_configuration, manager])?;
        this.get("entityManager")?.call("commit", &[])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &[r"Doctrine\ORM\OptimisticLockException"]) => {
            let exception = php::caught(thrown);
            this.get("entityManager")?.call("rollback", &[])?;
            return Err(php::exception(
                r"Sylius\Resource\Exception\RaceConditionException",
                &[&exception],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}
