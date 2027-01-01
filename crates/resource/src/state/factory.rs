//! `Factory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/State/Factory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\State\Factory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\FactoryInterface"])
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Symfony\ExpressionLanguage\ArgumentParserInterface",
        ])
        .property("private ContainerInterface $locator")
        .property("private ArgumentParserInterface $argumentParser")
        .method(
            "__construct(ContainerInterface $locator, ArgumentParserInterface $argumentParser)",
            constructor,
        )
        .method(
            "create(Operation $operation, Context $context): ?object",
            create,
        )
        .method(
            "private parseArgumentValues(array $arguments): array",
            parse_argument_values,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("locator", args[0].clone())?;
    this.set("argumentParser", args[1].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    if !operation.is_a(r"Sylius\Resource\Metadata\FactoryAwareOperationInterface") {
        return Ok(Value::Null);
    }
    let factory = operation.call("getFactory", &[])?;
    if !factory.is_truthy() {
        return Ok(Value::Null);
    }
    let arguments = this.call(
        "parseArgumentValues",
        &[&match operation.call("getFactoryArguments", &[])? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        }],
    )?;
    if php::is_callable(&[&factory])?.is_truthy() {
        return factory.run(&php::values(&arguments)?.iter().collect::<Vec<_>>());
    }
    if !this.get("locator")?.call("has", &[&factory])?.is_truthy() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Factory \"%s\" not found on operation \"%s\""),
                &factory,
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let factory_instance = this.get("locator")?.call("get", &[&factory])?;
    assert::is_instance_of(&[
        &factory_instance,
        &Value::from(r"Sylius\Resource\Factory\FactoryInterface"),
    ])?;
    let factory_method = operation.call("getFactoryMethod", &[])?;
    if factory_method.is_null() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("No Factory method was configured on operation \"%s\""),
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    factory_instance.call(
        &factory_method.text()?,
        &php::values(&arguments)?.iter().collect::<Vec<_>>(),
    )
}

/// `parseArgumentValues()`.
fn parse_argument_values(this: &Value, args: &[Value]) -> Outcome {
    let mut arguments = args[0].clone();
    for (key, mut value) in arguments.pairs()? {
        if !php::str_starts_with(&[&value, &Value::from("@=")])?.is_truthy() {
            value = php::concat(&[&Value::from("@="), &value])?;
            php::trigger_deprecation(&[
                &Value::from("sylius/resource-bundle"),
                &Value::from("1.14"),
                &Value::from(
                    "You passed \"%s\" as a string value in your repository arguments. If this is \
                 a value that needs to be parsed using the expression language, please prefix \
                 your string with \"@=\". In your case, use \"@=%s\".\"",
                ),
                &value,
                &value,
            ])?;
        }
        if !php::str_starts_with(&[&value, &Value::from("@=")])?.is_truthy() {
            php::assign(&mut arguments, &[Some(key.clone())], value.clone())?;
            continue;
        }
        value = php::substr(&[&value, &Value::from(2)])?;
        php::assign(
            &mut arguments,
            &[Some(key.clone())],
            this.get("argumentParser")?
                .call("parseExpression", &[&value])?,
        )?;
    }
    Ok(arguments)
}
