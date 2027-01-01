//! `ResourceDeleteHandler`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/ResourceDeleteHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\ResourceDeleteHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\ResourceDeleteHandlerInterface"])
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .method(
            "handle(ResourceInterface $resource, RepositoryInterface $repository): void",
            handle,
        )
        .register();
}

/// `handle()`.
fn handle(_: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let repository = &args[1];
    repository.call("remove", &[resource])?;
    Ok(Value::Null)
}
