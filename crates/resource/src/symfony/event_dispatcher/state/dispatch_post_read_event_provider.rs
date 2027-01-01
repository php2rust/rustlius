//! `DispatchPostReadEventProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/EventDispatcher/State/DispatchPostReadEventProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Symfony\EventDispatcher\State\DispatchPostReadEventProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProviderInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\State\ProviderInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\OperationEventDispatcherInterface",
        ])
        .property("private ProviderInterface $provider")
        .property("private OperationEventDispatcherInterface $operationEventDispatcher")
        .method(
            "__construct(\
                 ProviderInterface $provider, OperationEventDispatcherInterface \
                 $operationEventDispatcher)",
            constructor,
        )
        .method(
            "provide(Operation $operation, Context $context): object|array|null",
            provide,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("provider", args[0].clone())?;
    this.set("operationEventDispatcher", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let data = this
        .get("provider")?
        .call("provide", &[operation, context])?;
    if operation.is_a(r"Sylius\Resource\Metadata\CollectionOperationInterface")
        || operation.is_a(r"Sylius\Resource\Metadata\ShowOperationInterface")
    {
        this.get("operationEventDispatcher")?
            .call("dispatch", &[&Value::Null, operation, context])?;
    }
    Ok(data)
}
