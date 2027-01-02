//! `ObtainCreditCardAction`.
//!
//! Upstream: payum/payum-bundle/Action/ObtainCreditCardAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Action\ObtainCreditCardAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Action\ActionInterface",
            r"Payum\Core\GatewayAwareInterface",
        ])
        .uses(payum::gateway_aware::gateway_aware)
        .import(&[
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("protected $formFactory")
        .property("protected $httpRequest")
        .property("protected $httpRequestStack")
        .property("protected $templateName")
        .method(
            "__construct(FormFactoryInterface $formFactory, $templateName)",
            constructor,
        )
        .setter("setRequest(?Request $request = null): void", "httpRequest")
        .setter(
            "setRequestStack(?RequestStack $requestStack = null): void",
            "httpRequestStack",
        )
        .method("execute($request): void", execute)
        .method("supports($request)", supports)
        .method("protected createCreditCardForm()", create_credit_card_form)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let form_factory = &args[0];
    let template_name = &args[1];
    this.set("formFactory", form_factory.clone())?;
    this.set("templateName", template_name.clone())?;
    Ok(Value::Null)
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    call_static(
        r"Payum\Core\Exception\RequestNotSupportedException",
        "assertSupports",
        &[this, request],
    )?;
    let mut http_request = Value::Null;
    if this
        .get("httpRequest")?
        .is_a(r"Symfony\Component\HttpFoundation\Request")
    {
        http_request = this.get("httpRequest")?;
    } else if this
        .get("httpRequestStack")?
        .is_a(r"Symfony\Component\HttpFoundation\RequestStack")
    {
        if php::method_exists(&[
            &this.get("httpRequestStack")?,
            &Value::from("getMainRequest"),
        ])?
        .is_truthy()
        {
            http_request = this.get("httpRequestStack")?.call("getMainRequest", &[])?;
        } else {
            http_request = this
                .get("httpRequestStack")?
                .call("getMasterRequest", &[])?;
        }
    }
    if !http_request.is_truthy() {
        return Err(php::exception(
            r"Payum\Core\Exception\LogicException",
            &[&Value::from(
                "The action can be run only when http request is set.",
            )],
        )?);
    }
    let form = this.call("createCreditCardForm", &[])?;
    form.call("handleRequest", &[&http_request])?;
    if form.call("isSubmitted", &[])?.is_truthy() {
        let card = form.call("getData", &[])?;
        card.call("secure", &[])?;
        if form.call("isValid", &[])?.is_truthy() {
            request.call("set", &[&card])?;
            return Ok(Value::Null);
        }
    }
    let render_template = construct(
        r"Payum\Core\Request\RenderTemplate",
        &[
            &this.get("templateName")?,
            &Value::from(
                php_array!["model" => request.call("getModel", &[])?, "firstModel" => request.call("getFirstModel", &[])?, "form" => form.call("createView", &[])?, "actionUrl" => if request.call("getToken", &[])?.is_truthy() { request.call("getToken", &[])?.call("getTargetUrl", &[])? } else { Value::Null }],
            ),
        ],
    )?;
    this.get("gateway")?.call("execute", &[&render_template])?;
    Err(php::exception(
        r"Payum\Bundle\PayumBundle\Reply\HttpResponse",
        &[&construct(
            r"Symfony\Component\HttpFoundation\Response",
            &[
                &render_template.call("getResult", &[])?,
                &Value::from(200),
                &Value::from(
                    php_array!["Cache-Control" => "no-store, no-cache, max-age=0, post-check=0, pre-check=0", "X-Status-Code" => 200, "Pragma" => "no-cache"],
                ),
            ],
        )?],
    )?)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        request.is_a(r"Payum\Core\Request\ObtainCreditCard"),
    ))
}

/// `createCreditCardForm()`.
fn create_credit_card_form(this: &Value, _: &[Value]) -> Outcome {
    this.get("formFactory")?.call(
        "create",
        &[&Value::from(
            r"Payum\Bundle\PayumBundle\Form\Type\CreditCardType",
        )],
    )
}
