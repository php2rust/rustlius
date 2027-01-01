//! `RouteParametersProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Processor/RouteParametersProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\OrderPay\Processor\RouteParametersProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Processor\RouteParametersProcessorInterface",
        ])
        .import(&[
            r"Symfony\Component\ExpressionLanguage\ExpressionLanguage",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private ExpressionLanguage $expressionLanguage")
        .property("private RouterInterface $router")
        .method(
            "__construct(ExpressionLanguage $expressionLanguage, RouterInterface $router)",
            constructor,
        )
        .method(
            "process(\
                 string $route, array $rawParameters = [], int $referenceType = 1, array \
                 $context = []): string",
            process,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("expressionLanguage", args[0].clone())?;
    this.set("router", args[1].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let route = &args[0];
    let raw_parameters = &args[1];
    let reference_type = &args[2];
    let context = &args[3];
    let mut parameters = Value::from(PhpArray::new());
    for (key, raw_parameter) in raw_parameters.pairs()? {
        php::assign(
            &mut parameters,
            &[Some(key.clone())],
            php::strval(
                &this
                    .get("expressionLanguage")?
                    .call("evaluate", &[&raw_parameter, context])?,
            )?,
        )?;
    }
    this.get("router")?
        .call("generate", &[route, &parameters, reference_type])
}
