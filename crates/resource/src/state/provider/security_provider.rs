//! `SecurityProvider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Provider/SecurityProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Provider\SecurityProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProviderInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Metadata\OperationAccessCheckerInterface",
            r"Sylius\Resource\State\ProviderInterface",
        ])
        .property("private readonly ProviderInterface $provider")
        .property("private readonly OperationAccessCheckerInterface $operationAccessChecker")
        .method(
            "__construct(\
                 ProviderInterface $provider, OperationAccessCheckerInterface \
                 $operationAccessChecker)",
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
    this.set("operationAccessChecker", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let data = this
        .get("provider")?
        .call("provide", &[operation, context])?;
    if this
        .get("operationAccessChecker")?
        .call(
            "isGranted",
            &[
                operation,
                context,
                &Value::from(php_array!["object" => data.clone()]),
            ],
        )?
        .is_truthy()
    {
        return Ok(data);
    }
    let exception = construct(
        r"Symfony\Component\Security\Core\Exception\AccessDeniedException",
        &[&match operation.call("getSecurityMessage", &[])? {
            Value::Null => "Access denied.".into(),
            value => value,
        }],
    )?;
    exception.call(
        "setAttributes",
        &[&Value::from(
            php_array!["operation" => operation.clone(), "context" => context.clone()],
        )],
    )?;
    exception.call("setSubject", &[&data])?;
    Err(php::to_thrown(&exception))
}
