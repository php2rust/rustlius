//! `ObtainCreditCardActionBuilder`.
//!
//! Upstream: payum/payum-bundle/Builder/ObtainCreditCardActionBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Builder\ObtainCreditCardActionBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Payum\Core\Bridge\Spl\ArrayObject",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private FormFactoryInterface $formFactory")
        .property("private RequestStack $requestStack")
        .method(
            "__construct(FormFactoryInterface $formFactory, RequestStack $requestStack)",
            constructor,
        )
        .method("__invoke(...$arguments)", invoke)
        .method("build(ArrayObject $config)", build)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let form_factory = &args[0];
    let request_stack = &args[1];
    this.set("formFactory", form_factory.clone())?;
    this.set("requestStack", request_stack.clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    this.call("build", &args.iter().collect::<Vec<_>>())
}

/// `build()`.
fn build(this: &Value, args: &[Value]) -> Outcome {
    let config = &args[0];
    let action = construct(
        r"Payum\Bundle\PayumBundle\Action\ObtainCreditCardAction",
        &[
            &this.get("formFactory")?,
            &config.item(&Value::from("payum.template.obtain_credit_card"))?,
        ],
    )?;
    action.call("setRequestStack", &[&this.get("requestStack")?])?;
    Ok(action)
}
