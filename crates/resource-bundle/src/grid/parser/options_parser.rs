//! `OptionsParser`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Grid/Parser/OptionsParser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Grid\Parser\OptionsParser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Grid\Parser\OptionsParserInterface"])
        .uses(crate::controller::bc_layer_request::bc_layer_request)
        .import(&[
            r"Symfony\Component\DependencyInjection\ContainerInterface",
            r"Symfony\Component\ExpressionLanguage\ExpressionLanguage",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\PropertyAccess\PropertyAccessorInterface",
        ])
        .property("private ContainerInterface $container")
        .property("private ExpressionLanguage $expression")
        .property("private PropertyAccessorInterface $propertyAccessor")
        .method(
            "__construct(\
                 ContainerInterface $container, ExpressionLanguage $expression, \
                 PropertyAccessorInterface $propertyAccessor)",
            constructor,
        )
        .method(
            "parseOptions(array $parameters, Request $request, $data = null): array",
            parse_options,
        )
        .method(
            "private parseOption($parameter, Request $request, $data)",
            parse_option,
        )
        .method(
            "private parseOptionExpression(string $expression, Request $request)",
            parse_option_expression,
        )
        .method(
            "private parseOptionResourceField(string $value, $data)",
            parse_option_resource_field,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let container = &args[0];
    let expression = &args[1];
    let property_accessor = &args[2];
    this.set("container", container.clone())?;
    this.set("expression", expression.clone())?;
    this.set("propertyAccessor", property_accessor.clone())?;
    Ok(Value::Null)
}

/// `parseOptions()`.
fn parse_options(this: &Value, args: &[Value]) -> Outcome {
    let parameters = &args[0];
    let request = &args[1];
    let data = &args[2];
    php::array_map(&[
        &{
            let this = this.clone();
            let request = request.clone();
            let data = data.clone();
            php::closure(move |args| {
                let this = &this;
                let parameter = &args[0];
                if php::is_array(&[parameter])?.is_truthy() {
                    return this.call("parseOptions", &[parameter, &request, &data]);
                }
                this.call("parseOption", &[parameter, &request, &data])
            })
        },
        parameters,
    ])
}

/// `parseOption()`.
fn parse_option(this: &Value, args: &[Value]) -> Outcome {
    let parameter = &args[0];
    let request = &args[1];
    let data = &args[2];
    if !php::is_string(&[parameter])?.is_truthy() {
        return Ok(parameter.clone());
    }
    if same(
        &Value::from(0),
        &php::strpos(&[parameter, &Value::from("$")])?,
    ) {
        return this.call(
            "getFromRequest",
            &[request, &php::substr(&[parameter, &Value::from(1)])?],
        );
    }
    if same(
        &Value::from(0),
        &php::strpos(&[parameter, &Value::from("expr:")])?,
    ) {
        return this.call(
            "parseOptionExpression",
            &[&php::substr(&[parameter, &Value::from(5)])?, request],
        );
    }
    if same(
        &Value::from(0),
        &php::strpos(&[parameter, &Value::from("resource.")])?,
    ) {
        return this.call(
            "parseOptionResourceField",
            &[&php::substr(&[parameter, &Value::from(9)])?, data],
        );
    }
    if same(
        &Value::from(0),
        &php::strpos(&[parameter, &Value::from("resource[")])?,
    ) {
        return this.call(
            "parseOptionResourceField",
            &[&php::substr(&[parameter, &Value::from(8)])?, data],
        );
    }
    Ok(parameter.clone())
}

/// `parseOptionExpression()`.
fn parse_option_expression(this: &Value, args: &[Value]) -> Outcome {
    let mut expression = args[0].clone();
    let request = &args[1];
    expression = php::strval(&php::preg_replace_callback(&[
        &Value::from(r"/\$(\w+)/"),
        &{
            let this = this.clone();
            let request = request.clone();
            php::closure(move |args| {
                let this = &this;
                let matches = &args[0];
                let variable = this.call(
                    "getFromRequest",
                    &[&request, &matches.item(&Value::from(1))?],
                )?;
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

/// `parseOptionResourceField()`.
fn parse_option_resource_field(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let data = &args[1];
    this.get("propertyAccessor")?
        .call("getValue", &[data, value])
}
