//! `MainController`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Controller/MainController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Controller\MainController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Resource\Context\Initiator\RequestContextInitiatorInterface",
            r"Sylius\Resource\Metadata\Operation\HttpOperationInitiatorInterface",
            r"Sylius\Resource\State\ProcessorInterface",
            r"Sylius\Resource\State\ProviderInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private HttpOperationInitiatorInterface $operationInitiator")
        .property("private RequestContextInitiatorInterface $requestContextInitiator")
        .property("private ProviderInterface $provider")
        .property("private ProcessorInterface $processor")
        .method(
            "__construct(\
                 HttpOperationInitiatorInterface $operationInitiator, \
                 RequestContextInitiatorInterface $requestContextInitiator, ProviderInterface \
                 $provider, ProcessorInterface $processor)",
            constructor,
        )
        .method("__invoke(Request $request): Response", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("operationInitiator", args[0].clone())?;
    this.set("requestContextInitiator", args[1].clone())?;
    this.set("provider", args[2].clone())?;
    this.set("processor", args[3].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let mut operation = this
        .get("operationInitiator")?
        .call("initializeOperation", &[request])?;
    if operation.is_null() {
        return Err(php::exception(
            r"Sylius\Resource\Exception\RuntimeException",
            &[&Value::from("Operation should not be null.")],
        )?);
    }
    let context = this
        .get("requestContextInitiator")?
        .call("initializeContext", &[request])?;
    if operation.call("canWrite", &[])?.is_null() {
        operation = operation.call(
            "withWrite",
            &[&Value::from(
                !request.call("isMethodSafe", &[])?.is_truthy(),
            )],
        )?;
    }
    let data = this
        .get("provider")?
        .call("provide", &[&operation, &context])?;
    let valid = request.get("attributes")?.call(
        "getBoolean",
        &[&Value::from("is_valid"), &Value::from(true)],
    )?;
    if !valid.is_truthy() {
        operation = operation.call("withWrite", &[&Value::from(false)])?;
    }
    this.get("processor")?
        .call("process", &[&data, &operation, &context])
}
