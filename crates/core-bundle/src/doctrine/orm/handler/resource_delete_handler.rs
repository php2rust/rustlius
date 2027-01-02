//! `ResourceDeleteHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/Handler/ResourceDeleteHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\Handler\ResourceDeleteHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\ResourceDeleteHandlerInterface"])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Bundle\ResourceBundle\Controller\ResourceDeleteHandlerInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("private ResourceDeleteHandlerInterface $decoratedHandler")
        .property("private EntityManagerInterface $entityManager")
        .method(
            "__construct(\
                 ResourceDeleteHandlerInterface $decoratedHandler, EntityManagerInterface \
                 $entityManager)",
            constructor,
        )
        .method(
            "handle(ResourceInterface $resource, RepositoryInterface $repository): void",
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
    let repository = &args[1];
    this.get("entityManager")?.call("beginTransaction", &[])?;
    match php::attempt(|| {
        this.get("decoratedHandler")?
            .call("handle", &[resource, repository])?;
        this.get("entityManager")?.call("commit", &[])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Doctrine\DBAL\Exception\ForeignKeyConstraintViolationException"],
            ) =>
        {
            let exception = php::caught(thrown);
            this.get("entityManager")?.call("rollback", &[])?;
            return Err(php::exception(
                r"Sylius\Resource\Exception\DeleteHandlingException",
                &[
                    &Value::from("Cannot delete, the resource is in use."),
                    &Value::from("delete_error"),
                    &Value::from(409),
                    &Value::from(0),
                    &exception,
                ],
            )?);
        }
        Err(thrown) if php::is_thrown(&thrown, &[r"Doctrine\ORM\Exception\ORMException"]) => {
            let exception = php::caught(thrown);
            this.get("entityManager")?.call("rollback", &[])?;
            return Err(php::exception(
                r"Sylius\Resource\Exception\DeleteHandlingException",
                &[
                    &Value::from(
                        "Ups, something went wrong during deleting a resource, please try again.",
                    ),
                    &Value::from("something_went_wrong_error"),
                    &Value::from(500),
                    &Value::from(0),
                    &exception,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}
