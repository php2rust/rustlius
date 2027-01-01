//! `ParametersParser`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/ParametersParser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\ParametersParser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\ParametersParserInterface"])
        .uses(crate::controller::bc_layer_request::bc_layer_request)
        .import(&[
            r"Symfony\Component\DependencyInjection\ContainerInterface",
            r"Symfony\Component\ExpressionLanguage\ExpressionLanguage",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .property("private ContainerInterface $container")
        .property("private ExpressionLanguage $expression")
        .method(
            "__construct(ContainerInterface $container, ExpressionLanguage $expression)",
            constructor,
        )
        .method(
            "parseRequestValues(array $parameters, Request $request): array",
            parse_request_values,
        )
        .method(
            "private parseRequestValue($parameter, Request $request)",
            parse_request_value,
        )
        .method(
            "private parseRequestValueExpression(string $expression, Request $request)",
            parse_request_value_expression,
        )
        .method(
            "private parseRequestValueTypecast(string $parameter, Request $request)",
            parse_request_value_typecast,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let container = &args[0];
    let expression = &args[1];
    this.set("container", container.clone())?;
    this.set("expression", expression.clone())?;
    Ok(Value::Null)
}

/// `parseRequestValues()`.
fn parse_request_values(this: &Value, args: &[Value]) -> Outcome {
    let parameters = &args[0];
    let request = &args[1];
    php::array_map(&[
        &{
            let this = this.clone();
            let request = request.clone();
            php::closure(move |args| {
                let this = &this;
                let parameter = &args[0];
                if php::is_array(&[parameter])?.is_truthy() {
                    return this.call("parseRequestValues", &[parameter, &request]);
                }
                this.call("parseRequestValue", &[parameter, &request])
            })
        },
        parameters,
    ])
}

/// `parseRequestValue()`.
fn parse_request_value(this: &Value, args: &[Value]) -> Outcome {
    let parameter = &args[0];
    let request = &args[1];
    if !php::is_string(&[parameter])?.is_truthy() {
        return Ok(parameter.clone());
    }
    if same(
        &Value::from(0),
        &php::strpos(&[parameter, &Value::from("$")])?,
    ) {
        return call_static(
            r"Sylius\Bundle\ResourceBundle\Provider\RequestParameterProvider",
            "provide",
            &[request, &php::substr(&[parameter, &Value::from(1)])?],
        );
    }
    if same(
        &Value::from(0),
        &php::strpos(&[parameter, &Value::from("expr:")])?,
    ) {
        return this.call(
            "parseRequestValueExpression",
            &[&php::substr(&[parameter, &Value::from(5)])?, request],
        );
    }
    if same(
        &Value::from(0),
        &php::strpos(&[parameter, &Value::from("!!")])?,
    ) {
        return this.call("parseRequestValueTypecast", &[parameter, request]);
    }
    Ok(parameter.clone())
}

/// `parseRequestValueExpression()`.
fn parse_request_value_expression(this: &Value, args: &[Value]) -> Outcome {
    let mut expression = args[0].clone();
    let request = &args[1];
    expression = php::strval(&php::preg_replace_callback(&[
        &Value::from(r"/(\$\w+)/"),
        &{
            let this = this.clone();
            let request = request.clone();
            php::closure(move |args| {
                let this = &this;
                let matches = &args[0];
                let variable = this.call(
                    "getFromRequest",
                    &[
                        &request,
                        &php::substr(&[&matches.item(&Value::from(1))?, &Value::from(1)])?,
                    ],
                )?;
                if php::is_array(&[&variable])?.is_truthy()
                    || php::is_object(&[&variable])?.is_truthy()
                {
                    return Err(php::exception(
                        "InvalidArgumentException",
                        &[&php::sprintf(&[
                            &Value::from("Cannot use %s ($%s) as parameter in expression."),
                            &php::gettype(&[&variable])?,
                            &matches.item(&Value::from(1))?,
                        ])?],
                    )?);
                }
                Ok(if php::is_string(&[&variable])?.is_truthy() {
                    php::sprintf(&[&Value::from("\"%s\""), &php::addslashes(&[&variable])?])?
                } else {
                    variable.clone()
                })
            })
        },
        &expression,
    ])?)?;
    this.get("expression")?.call(
        "evaluate",
        &[
            &expression,
            &Value::from(php_array!["container" => this.get("container")?]),
        ],
    )
}

/// `parseRequestValueTypecast()`.
fn parse_request_value_typecast(this: &Value, args: &[Value]) -> Outcome {
    let parameter = &args[0];
    let request = &args[1];
    let list = php::explode(&[&Value::from(" "), parameter, &Value::from(2)])?;
    let typecast = list.item(&Value::from(0))?;
    let casted_value = list.item(&Value::from(1))?;
    let cast_function_name = php::concat(&[
        &php::substr(&[&typecast, &Value::from(2)])?,
        &Value::from("val"),
    ])?;
    assert::one_of(&[
        &cast_function_name,
        &Value::from(php_array!["intval", "floatval", "boolval"]),
        &Value::from("Variable can be casted only to int, float or bool."),
    ])?;
    cast_function_name.run(&[&this.call("parseRequestValue", &[&casted_value, request])?])
}
