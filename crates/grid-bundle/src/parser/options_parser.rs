//! `OptionsParser`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Parser/OptionsParser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Parser\OptionsParser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\GridBundle\Parser\OptionsParserInterface"])
        .import(&["Closure"])
        .method("parseOptions(array $parameters): array", parse_options)
        .method("private parseOption(mixed $parameter): mixed", parse_option)
        .method(
            "private parseOptionCallable(string $callable): Closure",
            parse_option_callable,
        )
        .register();
}

/// `parseOptions()`.
fn parse_options(this: &Value, args: &[Value]) -> Outcome {
    let parameters = &args[0];
    php::array_map(&[
        &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let parameter = &args[0];
                if php::is_array(&[parameter])?.is_truthy() {
                    return this.call("parseOptions", &[parameter]);
                }
                this.call("parseOption", &[parameter])
            })
        },
        parameters,
    ])
}

/// `parseOption()`.
fn parse_option(this: &Value, args: &[Value]) -> Outcome {
    let parameter = &args[0];
    if !php::is_string(&[parameter])?.is_truthy() {
        return Ok(parameter.clone());
    }
    if php::str_starts_with(&[parameter, &Value::from("callable:")])?.is_truthy() {
        return this.call(
            "parseOptionCallable",
            &[&php::substr(&[parameter, &Value::from(9)])?],
        );
    }
    Ok(parameter.clone())
}

/// `parseOptionCallable()`.
fn parse_option_callable(_: &Value, args: &[Value]) -> Outcome {
    let callable = &args[0];
    if !php::is_callable(&[callable])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Grid\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("%s is not a callable."),
                callable,
            ])?],
        )?);
    }
    Ok(callable.clone())
}
