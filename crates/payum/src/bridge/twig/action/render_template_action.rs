//! `RenderTemplateAction`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Twig/Action/RenderTemplateAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Twig\Action\RenderTemplateAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .import(&[r"Twig\Environment"])
        .property("protected $twig")
        .property("protected $layout")
        .method("__construct(Environment $twig, $layout)", constructor)
        .method("execute($request)", execute)
        .method("supports($request)", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let twig = &args[0];
    let layout = &args[1];
    this.set("twig", twig.clone())?;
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
        &[&this.get("twig")?.call(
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
