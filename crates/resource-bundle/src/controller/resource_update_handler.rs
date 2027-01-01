//! `ResourceUpdateHandler`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/ResourceUpdateHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\ResourceUpdateHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\ResourceUpdateHandlerInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("private ?StateMachineInterface $stateMachine")
        .setter(
            "__construct(?StateMachineInterface $stateMachine)",
            "stateMachine",
        )
        .method(
            "handle(\
                 ResourceInterface $resource, RequestConfiguration $requestConfiguration, \
                 ObjectManager $manager): void",
            handle,
        )
        .register();
}

/// `handle()`.
fn handle(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let request_configuration = &args[1];
    let manager = &args[2];
    if !this.get("stateMachine")?.is_null()
        && request_configuration
            .call("hasStateMachine", &[])?
            .is_truthy()
    {
        this.get("stateMachine")?
            .call("apply", &[request_configuration, resource])?;
    }
    manager.call("flush", &[])?;
    Ok(Value::Null)
}
