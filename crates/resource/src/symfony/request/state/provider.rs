//! `Provider`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Request/State/Provider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Request\State\Provider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\State\ProviderInterface"])
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Symfony\ExpressionLanguage\ArgumentParserInterface",
            r"Sylius\Resource\Symfony\Request\RepositoryArgumentResolver",
        ])
        .property("private ContainerInterface $locator")
        .property("private RepositoryArgumentResolver $argumentResolver")
        .property("private ArgumentParserInterface $argumentParser")
        .method(
            "__construct(\
                 ContainerInterface $locator, RepositoryArgumentResolver $argumentResolver, \
                 ArgumentParserInterface $argumentParser)",
            constructor,
        )
        .method(
            "provide(Operation $operation, Context $context): object|array|null",
            provide,
        )
        .method(
            "private parseArgumentValues(array $arguments): array",
            parse_argument_values,
        )
        .method(
            "private parseStringValue(string $value): mixed",
            parse_string_value,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("locator", args[0].clone())?;
    this.set("argumentResolver", args[1].clone())?;
    this.set("argumentParser", args[2].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let mut reflector = Value::Null;
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    let mut repository = operation.call("getRepository", &[])?;
    if request.is_null() || repository.is_null() {
        return Ok(Value::Null);
    }
    let mut repository_instance = Value::Null;
    let mut arguments = this.call(
        "parseArgumentValues",
        &[&match operation.call("getRepositoryArguments", &[])? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        }],
    )?;
    if php::is_string(&[&repository])?.is_truthy() {
        let mut default_method: Value =
            if operation.is_a(r"Sylius\Resource\Metadata\CollectionOperationInterface") {
                "createPaginator".into()
            } else {
                "findOneBy".into()
            };
        if operation.is_a(r"Sylius\Resource\Metadata\BulkOperationInterface") {
            default_method = "findById".into();
        }
        let custom_method = operation.call("getRepositoryMethod", &[])?;
        let method = match custom_method.clone() {
            Value::Null => default_method.clone(),
            value => value,
        };
        if !this
            .get("locator")?
            .call("has", &[&repository])?
            .is_truthy()
        {
            return Err(php::exception(
                r"Sylius\Resource\Exception\RuntimeException",
                &[&php::sprintf(&[
                    &Value::from("Repository \"%s\" not found on operation \"%s\"."),
                    &repository,
                    &match operation.call("getName", &[])? {
                        Value::Null => "".into(),
                        value => value,
                    },
                ])?],
            )?);
        }
        repository_instance = this.get("locator")?.call("get", &[&repository])?;
        if !php::str_starts_with(&[&method, &Value::from("find")])?.is_truthy()
            && !php::method_exists(&[&repository_instance, &method])?.is_truthy()
        {
            let mut error_message = php::sprintf(&[
                &Value::from(
                    "Method \"%s\" not found on repository \"%s\". You can either add it or \
                 configure another one in the repositoryMethod option for your operation.",
                ),
                &method,
                &php::get_debug_type(&[&repository_instance])?,
            ])?;
            if same(&Value::from("createPaginator"), &method) {
                error_message = php::sprintf(&[
                    &Value::from(
                        "Method \"%s\" not found on repository \"%s\". You can use the \"%s\" trait on \
                 this repository class.",
                    ),
                    &method,
                    &php::get_debug_type(&[&repository_instance])?,
                    &Value::from(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\CreatePaginatorTrait"),
                ])?;
            }
            return Err(php::exception(
                r"Sylius\Resource\Exception\RuntimeException",
                &[&error_message],
            )?);
        }
        repository = Value::from(php_array![repository_instance.clone(), method.clone()]);
    }
    match php::attempt(|| {
        reflector = call_static(
            r"Sylius\Resource\Reflection\CallableReflection",
            "from",
            &[&repository],
        )?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["ReflectionException"]) => {
            let exception = php::caught(thrown);
            if repository_instance.is_null() {
                return Err(php::to_thrown(&exception));
            }
            let callable = Value::from(php_array![repository_instance.clone(), "__call"]);
            reflector = call_static(
                r"Sylius\Resource\Reflection\CallableReflection",
                "from",
                &[&callable],
            )?;
        }
        Err(thrown) => return Err(thrown),
    }
    if same(&Value::from(PhpArray::new()), &arguments) {
        arguments = this
            .get("argumentResolver")?
            .call("getArguments", &[&request, &reflector])?;
    }
    let data = repository.run(&php::values(&arguments)?.iter().collect::<Vec<_>>())?;
    if data.is_a(r"Pagerfanta\PagerfantaInterface") {
        let current_page = request
            .get("query")?
            .call("getInt", &[&Value::from("page"), &Value::from(1)])?;
        data.call("setCurrentPage", &[&current_page])?;
    }
    Ok(data)
}

/// `parseArgumentValues()`.
fn parse_argument_values(this: &Value, args: &[Value]) -> Outcome {
    let mut arguments = args[0].clone();
    for (key, value) in arguments.pairs()? {
        if php::is_array(&[&value])?.is_truthy() {
            php::assign(
                &mut arguments,
                &[Some(key.clone())],
                this.call("parseArgumentValues", &[&value])?,
            )?;
            continue;
        }
        if !php::is_scalar(&[&value])?.is_truthy() {
            return Err(php::exception(
                r"Sylius\Resource\Exception\InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("Parameter \"%s\" should be a scalar or an array."),
                    &key,
                ])?],
            )?);
        }
        php::assign(
            &mut arguments,
            &[Some(key.clone())],
            if php::is_string(&[&value])?.is_truthy() {
                this.call("parseStringValue", &[&value])?
            } else {
                value.clone()
            },
        )?;
    }
    Ok(arguments)
}

/// `parseStringValue()`.
fn parse_string_value(this: &Value, args: &[Value]) -> Outcome {
    let mut value = args[0].clone();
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
        return Ok(value);
    }
    value = php::substr(&[&value, &Value::from(2)])?;
    this.get("argumentParser")?
        .call("parseExpression", &[&value])
}
