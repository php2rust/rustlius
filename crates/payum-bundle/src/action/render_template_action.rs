//! `RenderTemplateAction`.
//!
//! Upstream: payum/payum-bundle/Action/RenderTemplateAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Action\RenderTemplateAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .import(&[r"Symfony\Component\Templating\EngineInterface"])
        .property("protected $layout")
        .property("private EngineInterface $templating")
        .method(
            "__construct(EngineInterface $templating, $layout = null)",
            constructor,
        )
        .method("execute($request): void", execute)
        .method("supports($request)", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let templating = &args[0];
    let layout = &args[1];
    this.set("templating", templating.clone())?;
    this.set("layout", layout.clone())?;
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
    request.call(
        "setResult",
        &[&this.get("templating")?.call(
            "render",
            &[
                &request.call("getTemplateName", &[])?,
                &php::array_replace(&[
                    &Value::from(php_array!["layout" => this.get("layout")?]),
                    &request.call("getParameters", &[])?,
                ])?,
            ],
        )?],
    )?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    Ok(Value::from(
        request.is_a(r"Payum\Core\Request\RenderTemplate"),
    ))
}
