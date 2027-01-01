//! `TwigErrorRenderer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/ErrorRenderer/TwigErrorRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UiBundle\Twig\ErrorRenderer\TwigErrorRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Symfony\Component\ErrorHandler\ErrorRenderer\ErrorRendererInterface"])
.import(&[r"Symfony\Component\ErrorHandler\Exception\FlattenException", "Throwable", r"Twig\Environment"])
.property(r"private \Symfony\Bridge\Twig\ErrorRenderer\TwigErrorRenderer $decoratedTwigErrorRenderer")
.property("private Environment $twig")
.property("private iterable $templateFinders")
.property("private bool $debug")
.method("__construct(\
                 \\Symfony\\Bridge\\Twig\\ErrorRenderer\\TwigErrorRenderer \
                 $decoratedTwigErrorRenderer, Environment $twig, iterable $templateFinders, \
                 bool $debug)", constructor)
.method("render(Throwable $exception): FlattenException", render)
.method("private findTemplate(int $statusCode): ?string", find_template)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedTwigErrorRenderer", args[0].clone())?;
    this.set("twig", args[1].clone())?;
    this.set("templateFinders", args[2].clone())?;
    this.set("debug", args[3].clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let exception = &args[0];
    let template;
    let flatten_exception = call_static(
        r"Symfony\Component\ErrorHandler\Exception\FlattenException",
        "createFromThrowable",
        &[exception],
    )?;
    if this.get("debug")?.is_truthy()
        || !({
            template = this.call(
                "findTemplate",
                &[&flatten_exception.call("getStatusCode", &[])?],
            )?;
            template.clone()
        })
        .is_truthy()
    {
        return this
            .get("decoratedTwigErrorRenderer")?
            .call("render", &[exception]);
    }
    flatten_exception.call("setAsString", &[&this.get("twig")?.call("render", &[&template, &Value::from(php_array!["exception" => flatten_exception.clone(), "status_code" => flatten_exception.call("getStatusCode", &[])?, "status_text" => flatten_exception.call("getStatusText", &[])?])])?])
}

/// `findTemplate()`.
fn find_template(this: &Value, args: &[Value]) -> Outcome {
    let status_code = &args[0];
    for (_, template_finder) in this.get("templateFinders")?.pairs()? {
        let template = template_finder.call("findTemplate", &[status_code])?;
        if !template.is_null() {
            return Ok(template);
        }
    }
    Ok(Value::Null)
}
